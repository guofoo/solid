# loftturn1: the agy engineer's hand-back (2026-12-18, 16:25)

The engineer's report (`report.md` in its folder), kept as it came. Head `f74accf9`, one commit on `main`, one file: `crates/engine/tests/loft_frames.rs` (+210).

---

# loftturn1 hand-back (2026-12-18, 16:25:31 PST)

## Test name and place

- Function: `oblique_off_centre_rectangles_hold_their_place_and_turn_on_every_plane`
- File: [loft_frames.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyB/crates/engine/tests/loft_frames.rs#L160-L359) (`crates/engine/tests/loft_frames.rs`, lines 160–359; doc comment starts at line 156)
- Production code changed: none.

The test runs a 24-cell table (3 planes × 2 heights `above`/`below` × 2 first-section draw directions `ccw`/`cw` × 2 second-section draw directions `ccw`/`cw`). Every cell asserts `mesh.exact`, `mesh.volume` within `1e-5` of the hand figure, all three axes of `mesh.exact_bounds` within `1e-6` of the hand bounds, and all 8 world corners present in `mesh.positions` within `1e-4` mm.

## Hand figures and derivation

All expected figures are written literally in the test without calling `plane_axes` or rotation helpers from the code under test.

- **Local rectangles** (centre `(30, 5)`, unit side directions `a = (4/5, 3/5)` and `b = (-3/5, 4/5)`):
  - First rectangle (`20 × 10`, half-axes `10a = (8, 6)` and `5b = (-3, 4)`, area `200 mm²`):
    `(25, -5)`, `(41, 7)`, `(35, 15)`, `(19, 3)`.
    Reversed draw (`cw` from corner 2): `(35, 15)`, `(41, 7)`, `(25, -5)`, `(19, 3)`.
  - Second rectangle (scaled `1.5`, `30 × 15`, half-axes `15a = (12, 9)` and `7.5b = (-4.5, 6)`, area `450 mm²`):
    `(22.5, -10)`, `(46.5, 8)`, `(37.5, 20)`, `(13.5, 2)`.
    Reversed draw (`cw` from corner 2): `(37.5, 20)`, `(46.5, 8)`, `(22.5, -10)`, `(13.5, 2)`.
  - Combined local `(u, v)` bounds (second contains first): `u ∈ [13.5, 46.5]`, `v ∈ [-10, 20]`.
- **Volume** (frustum of similar rectangles `h = 40 mm` apart):
  `V = (40 / 3) * (200 + sqrt(200 * 450) + 450) = (40 / 3) * (200 + 300 + 450) = 38000 / 3 = 12666.666667 mm³`.
- **World bounds and 8 corners by base plane**:
  - `Plane::Xy` (`u = +X`, `v = +Y`, `n = +Z` → `(u, v, h)`):
    - `above` (`h = +40`): bounds `[13.5, -10, 0]..[46.5, 20, 40]`; corners `[25, -5, 0]`, `[41, 7, 0]`, `[35, 15, 0]`, `[19, 3, 0]`, `[22.5, -10, 40]`, `[46.5, 8, 40]`, `[37.5, 20, 40]`, `[13.5, 2, 40]`.
    - `below` (`h = -40`): bounds `[13.5, -10, -40]..[46.5, 20, 0]`; same `h = 0` corners and second corners at `z = -40`.
  - `Plane::Xz` (`u = +X`, `v = -Z`, `n = +Y` → `(u, h, -v)`):
    - `above` (`h = +40`): bounds `[13.5, 0, -20]..[46.5, 40, 10]`; corners `[25, 0, 5]`, `[41, 0, -7]`, `[35, 0, -15]`, `[19, 0, -3]`, `[22.5, 40, 10]`, `[46.5, 40, -8]`, `[37.5, 40, -20]`, `[13.5, 40, -2]`.
    - `below` (`h = -40`): bounds `[13.5, -40, -20]..[46.5, 0, 10]`; same `h = 0` corners and second corners at `y = -40`.
  - `Plane::Yz` (`u = -Z`, `v = +Y`, `n = +X` → `(h, v, -u)`):
    - `above` (`h = +40`): bounds `[0, -10, -46.5]..[40, 20, -13.5]`; corners `[0, -5, -25]`, `[0, 7, -41]`, `[0, 15, -35]`, `[0, 3, -19]`, `[40, -10, -22.5]`, `[40, 8, -46.5]`, `[40, 20, -37.5]`, `[40, 2, -13.5]`.
    - `below` (`h = -40`): bounds `[-40, -10, -46.5]..[0, 20, -13.5]`; same `h = 0` corners and second corners at `x = -40`.

## Take-out (turn sign flipped)

- **What was flipped** (uncommitted, while no other build was running, 16:14:56–16:15:41 PST): in [loft.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyB/crates/engine/src/exact/recipe/loft.rs#L136) (`crates/engine/src/exact/recipe/loft.rs:136`), changed `axis[1].atan2(axis[0]).to_degrees()` to `-axis[1].atan2(axis[0]).to_degrees()`.
- **Result**: `parallel_rectangles_need_not_follow_either_grid` still passed, confirming review BQ's finding F3; the new test failed on content.
- **Failing line**: `crates/engine/tests/loft_frames.rs:334:21`
- **Printed output**:
  ```text
  thread 'oblique_off_centre_rectangles_hold_their_place_and_turn_on_every_plane' (284538758) panicked at crates/engine/tests/loft_frames.rs:334:21:
  Xy above first=ccw second=ccw: bounds [-3.299999999999999, -42.4, 0.0]..[29.700000000000003, -12.399999999999999, 40.00000000000001] != [13.5, -10.0, 0.0]..[46.5, 20.0, 40.0]
  ```
- **Restored**: `crates/engine/src/exact/recipe/loft.rs:136` restored to `axis[1].atan2(axis[0]).to_degrees()` before committing and running the full crate test suite.

## Runs

All cargo commands ran with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Timestamps from `date` (PST, 2026-12-18).

| Command | Context / time | Exit | Passed | Failed | Ignored | Seconds |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| `cargo test --release --offline -p solid-engine --test loft_frames` | Initial build, uncommitted test (16:10:17) | 0 | 4 | 0 | 0 | 241s wall (3m 59s compile, 0.34s test) |
| `cargo test --release --offline -p solid-engine --test loft_frames` | Take-out: `loft.rs:136` sign flipped (16:14:56–16:15:41) | 101 | 3 | 1 | 0 | 5.45s compile, 0.08s test |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | Final head `f74accf9`, sign restored (16:16:53–16:25:12) | 0 | 468 | 0 | 0 | 469s wall (51.41s compile, 396.42s across 45 test binaries) |

## What was not run

- `solid-model`, `solid-viewport`, `solid-worker`, and `solid` app tests (only `crates/engine/tests/loft_frames.rs` changed).
- Demo scripts (`tools/gate/demos.sh`), volume gate (`tools/gate/volumes.sh`), and the `solid` binary (per brief, nothing starts the application in this task).

## End state

- `git status --short`: empty
- `git log --oneline main..loftturn1`:
  ```text
  f74accf9 Test oblique off-centre Loft bounds and corners on all planes (review BQ F3)
  ```
