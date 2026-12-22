# `shelldrop1`, law V round 3: the engineer's report (Opus), 2026-12-20

Saved by the architect at the hand-back (about 17:36), verbatim. Head `e50ebddd` on
`shelldrop1`, worktree `agyD`: four commits in `vendor/csg_brep_model/src/ops/shell_check.rs`
and one in the app's test `app/src/mass_properties/about/walls.rs`.

---

## shelldrop1, law V round 3: hand-back (fresh Opus engineer)

**Summary:** all three holes are closed, and so are two holes of my own. A fourth commit settles the gap you raised in your read (architect-read-shelldrop1-lawv-round3.md, on main at 7c190e60). All four tables are identical before and after on the final code. One app test was red on this branch already at 8ae1e6ec; it is now fixed in a separate `app/` commit. Every run is green.

- Worktree: /Users/edwardtan/git/solid-new/.worktrees/new/agyD, branch `shelldrop1`.
- Times from `date`: started about 13:54 (the note in my scratch folder says 13:54; the folder was made at 13:53:16). Last check 17:34:06, 2026-12-20.
- Load at the start: 13.7 / 10.4 / 9.1, 67% idle, 2 app runs already on the machine.

### My own findings, first

- **A. A spline read as planar took the plane-plane fast path on its midpoint plane (also on main).** `Carrier::read` treats a spline that is planar within `DIST*0.01` as the plane through its uv midpoint with its midpoint normal. `matches` then accepted it on that alone. Reproducer: a biquadratic floor 1.0045e-6 mm off at its edges was accepted.
  - Repair: `Carrier.flat`. Only a face whose surface kind is `SurfaceKind::Plane` takes the plane-plane fast path. Any other face goes to the bounded route's per-patch Bézier proof.
  - Your read flagged this as the change most likely to cost Lofts their route. The tables show it costs none.
- **B. The axis tilt was counted once in the cone's angle bound.** The old term was `+ang_axis`. Turning a vector about two axes that differ by α parts it by up to 2α (at θ = π). It is now `axis_turn = 2·ang_axis·(1+ang_axis)`.
  - The message's suggested `shift/x_min` would undercount by half: a shift s turns the radial normal by up to 2s/r at a half turn.
- **C. Not repaired, left on main as it was.** The fast path's cone, sphere and torus arms of `Carrier::matches` also compare axis tilt and shift at the carrier's origin only. Tilt × reach and shift/r are not in their bounds. This is the same class as hole 1, in main's code. I did not touch it.

### Each hole

**Hole 1, plane against plane: a bound.**
- Where: `plane_face_within` (new, just before `swept_rim`) and `face_reach`. It is used in two places:
  - `Carrier::matches` (fast path), with `reach` computed in `verify`;
  - `matches_parent_bounded`, Plane arm with a planar candidate.
- The bound: `|d(p)| ≤ |d_mid| + reach·tilt + d_round` at every point of the face, with `d_round = 128u·(|p_mid|+|origin|+|wall|+reach)`.
- Why it holds over the whole face: for p on the result's plane, `(p−p_mid)·n_mid = 0`, so `|(p−p_mid)·normal| ≤ |p−p_mid|·|normal×n_mid| ≤ reach·tilt`.
  - `reach` is the farthest corner of the kernel's face box from `p_mid`. The box is the union of the vertex and edge-curve boxes, each widened by its tolerance; a line's and a B-spline's boxes hold the curve.
  - No box, or a box that is not finite, means no acceptance.
  - A plane's normal is the same everywhere, so the tilt and side checks hold everywhere.
- The reviewer's strictly planar control (main passes it at 2.00000125 mm) is covered: row `strictly_planar_tilted_floor`, gap 2.0000012500630064, refused.

**Hole 2, axis shift in the cone's angle bound: a bound.**
- Where: `rev_bound_against_cone`, where `a_bound` is computed.
- `delta = 2·shift_axis + 2·ang_axis·(z_max + r_max + shift_axis)`; refused unless `delta < x_min/2`.
- `a_bound = old meridian terms + axis_turn + base_turn + bearing_turn + a_round`, where:
  - `axis_turn = 2·ang_axis·(1+ang_axis)`;
  - `base_turn = delta/(x_min(1−budget_a) − delta)`;
  - `bearing_turn = delta/(x_min−delta)`.
- Why: the angle at the face's point F is bounded by one triangle through C, the generator turned about the cone's own axis (with `a = ±axis` on `r_axis`'s side). Each of the three legs has its term:
  - (i) the old meridian terms bound angle(n_C, N(C));
  - (ii) `axis_turn` plus `base_turn` bound angle(n_F, n_C): `|T×d_f − T×d_c| ≤ |T|·delta` and `|T×d_c| ≥ |T|·x_min·(1−budget_a)`;
  - (iii) `bearing_turn` bounds angle(N(C), N(F)): `|F−C| ≤ delta`.
- The comment names every quantity and where it stands. `budget_a < 1/2` is now refused otherwise; every caller passes at most ANGLE.

**Your read's gap is settled by the fourth commit, 63d0ac61.** Your step-(a) objection was right: n_F at turn 0 is not "the generator's normal turned about r_axis". I added the missing leg (`base_turn`) instead of keeping your case split.
- It can only refuse more. On real Shells `delta` is about 1e-15, and the tables do not move.
- There is no test that goes red with `base_turn` alone out, because `bearing_turn` already refuses every reproducer. It is there for the proof.

**Hole 3, the normal's side: a refusal unless proved.**
- Where: `rev_bound_against_cone`, the `sense` check after `t_min`.
- `t_gen_i = (slope·tx_i + tz_i)/hyp` are the Bernstein coefficients of the hodograph's part along the cone's line. Every coefficient must be beyond `64u·t_max` on one side, the same side on every span. Otherwise the face is refused.
- Why: with one sense on every span, a turn derivative that is never zero (radius > x_min/2) and the angle within budget, the midpoint's side check carries over the whole face.
- Doubling back at a break, a stop (a zero coefficient) and a turn inside a span are all refused.
- The stop-and-go case is a right surface with a degenerate parametrisation. Main refuses it too.

### The four tables: before (8ae1e6ec) and after (final code), byte-identical

| Table | Before | After |
| --- | --- | --- |
| matrix | 63 exact of 72, 9 triangles | same |
| extra | 288 exact of 312, 24 triangles | same |
| tracked Shells | 109 rows, all exact | same |
| cells | 704: 562 exact, 135 triangles, 7 err | same |

- The rows were compared with `diff` and are identical, digits included. The before run was at 8ae1e6ec; the after runs were on all repairs, then again on 63d0ac61.
- Program: my own `S/probe/tables.rs`, the same program for before and after (the cover allows this), run through a temporary `crates/model/tests/zz_r3_tables.rs`, since removed.
- It reads the display worker's final answer, as the brief said. AGENTS.md now asks `build_within` for exactness checks; both sides used the same reader.
- Here `S` is /private/tmp/claude-501/s/283008210176/scratchpad/opus/shelldrop1-r3.

### Your size question

A plane is refused by `d_round` alone when `|p_mid|+|origin|+reach` reaches about 7.04e7 mm. Measured with a throwaway facade probe (since deleted) on a `make_box` bar of L × 100 × 100 with a 2 mm wall and its top open:

| L (mm) | Head | 8ae1e6ec |
| --- | --- | --- |
| 5e6 to 7.02e7 | exact, hand figure | exact |
| 7.04e7 to 1e8 | refused ("could not verify a normal offset") | exact |
| 2e8 | the kernel's offset fails | same |
| cube of 5e6 or more | the mass integrator fails before verify | same |

- A 5,000,000 mm block builds exact on the head.
- If you want the threshold beyond the kernel's own limit, `d_round` can be 16u, which still covers the rounding with a margin of about 2. I did not change it.

### New tests (in `ops::shell_check::tests`) and their take-outs

Every take-out below was redone alone on the final head: red, restored (`cmp` RESTORED), green.

1. **`law_v_plane_against_plane_holds_over_the_whole_face`**: the reviewer's wedge; tilted the other way; far from the origin at (1e5, 1e5, 1e5); strictly planar; three untilted controls. Each case first asserts its measured gap against 2+DIST.
   - Take-out: the reach term (`d_mid + reach*tilt + d_round` → `d_mid`). Panic: `plane against plane, wrong answers (a control refused or a case passed): ["review_cq2_tilted_floor_spline_underside (gap 2.000001257663006): None", "tilted_the_other_way (gap 2.000001257663007): None", "tilted_far_from_the_origin (gap 2.0000012576638255): None", "strictly_planar_tilted_floor (gap 2.0000012500630064): None"]`
2. **`law_v_spline_read_as_planar_is_held_over_its_patches`** (finding A): refused at rise 1.0045e-6, passes at 0.990e-6.
   - Take-out: `self.flat && result.flat` → `true && true`. Panic: `assertion left == right failed: spline_floor_off_at_its_edges (2 + 1.0045e-6 mm at its edges, 2 + 9.996000000000001e-7 in its middle): None`
3. **`law_v_cone_axis_shift_is_in_the_angle_bound`**: shifts of 2.5e-7 and 1e-8 in X, 2.5e-7 in Y, and 1e-8 at a bevel's least radius of 1.67 mm, with unshifted controls at R = 12 and R = 4. The cutter's bevel is rewritten as three spans so that it takes the bounded route. Each case first asserts its measured angle against ANGLE.
   - Take-out: the three terms back to `+ang_axis`. Panic: `cone axis shift, wrong answers ...: ["review_cq2_shift_x_2_5e-7 (angle 1.7972807824630775e-8): None", "shift_x_1e-8 (angle 7.189127181665995e-10): None", "least_radius_shift_x_1e-8 (angle 3.851794393776859e-9): None"]`
   - The Y shift stays refused under this take-out by another term.
4. **`law_v_cone_generator_runs_one_way_on_every_span`**: the reviewer's generator, one that doubles back inside a span, and one that stops and goes on, each on the candidate and on the parent, with a straight control. Each case first asserts by its normals' dot whether the surface is a right one.
   - Take-out: the sense check off. Panic: `generator's sense, wrong answers ...: ["candidate review_cq2_runs_back_across_a_break (normals' dot -1): None", "parent review_cq2_runs_back_across_a_break (normals' dot -1): None"]`
   - The doubling back inside a span and the stop stay refused under this take-out by the old `t_min` check.

### A red app test this branch already had, now fixed (e50ebddd, `app/` only, separate from `vendor/`)

`mass_properties::about::walls::ordinary_shell_walls` failed: `Soft 1 scale 1 wall 0.05 forced false ... left: [true, true, true, true, true] right: [true, true, false, false, false]`.
- It fails the same way with 8ae1e6ec's `shell_check.rs` (run at count 1, 435 s), so it comes from earlier rounds and not from this one.
- A temporary listing run found 10 unforced Soft rows that now build exact (scale 1 walls 0.05 and 0.06; scale 100 every wall). Every value shown is within its step of the hand figures; for example 87.342 mm³ against a hand figure of 87.3425.
- The keep table now has `Soft if !forced => [true; 5]`. This is your call: drop the commit if you want it handled differently.

### Runs (each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `--release --offline`)

**On the final head (63d0ac61 code, plus e50ebddd for the app run):**

| Run | Exit | Passed | Failed | Ignored | Seconds | Note |
| --- | --- | --- | --- | --- | --- | --- |
| Facade whole crate, `ulimit -t 7200` | 0 | 64 | 0 | 10 | 2462 wall | 14 binaries. `kernel_tangent_end`: 2 passed, 1 ignored, 1034 s. The lib's 900 s is `a_worker_that_never_replies_times_out`, which waits out hang-seconds by design. |
| Engine whole crate | 0 | 493 | 0 | 0 | 674 | 50 binaries |
| App `mass_properties::` plus the 25 filters of `docs/notes/2026-12-20/app-source-guards.txt` (the seven briefed ones among them), `--bin solid` | 0 | 140 | 0 | 0 | 757 | ps count read **0**. `mass_properties` 39; seam 6, clocks 2, temp_places 7, sources 17, new_features 5, window 5, demo_lines 2. |
| `tools/gate/volumes.sh` | 0 | — | — | — | 102 | "39 bodies compared, 0 not compared, all as recorded" |
| Model tests whose names hold "shell" (`-- shell`) | 0 | 5 | 0 | 0 | 140 | |
| `ops::shell_check` lib tests | 0 | 17 | 0 | 0 | 8 | |

- **The model's `shell_documents` and `shell_walls` were not run.** Neither exists on this branch or on main. `crates/model/tests/shell_walls.rs` is only on shellwalls1, ready5, ready6, loftmatch1 and focusheld1; `shell_documents` exists in no branch.

**Earlier runs, not repeated on the head:**

| Run | At | Exit | Passed | Failed | Ignored | Seconds | Note |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Kernel | e7cdb4c5 | 0 | 2590 | 0 | 0 | 268 | Through my copy of the earlier engineer's setup, `S/brep_run/Cargo.toml`, with its own target dir. No commit touches `vendor/csg_brep`. |
| Facade whole crate | e7cdb4c5 | 0 | 64 | 0 | 10 | 2419 | `kernel_tangent_end` took 1062 s |
| Engine whole crate | e7cdb4c5 | 0 | 493 | 0 | 0 | 558 | |
| App `mass_properties::` | e7cdb4c5 | 101 | 38 | 1 | 0 | 486 | ps count read 1; the walls failure above |
| Walls test with 8ae1e6ec's `shell_check.rs` | — | 101 | — | 1 | — | 436 | ps count 1 |
| Listing run (test temporarily non-panicking, restored after) | head | 0 | — | — | — | 787 | ps count 1 |

### Departures, and what I did not run

- **Not in the foreground.** Long runs went to the background, by the harness after 180 s or by me. There was still only ever one cargo command at a time, and each was waited for. None of mine is left running; the 20 `cargo test` processes on the machine at the end belong to other workers.
- **Not run:**
  - the model's whole crate;
  - the app's whole crate;
  - the demos;
  - the kernel suite on 63d0ac61 (the kernel is unchanged);
  - a test that isolates `base_turn` (none can go red);
  - the fast-path cone, sphere and torus arms (finding C);
  - a `dropM` worktree for main, which I never created.

### Log and status

`git log --oneline 8ae1e6ec..HEAD`:
```
e50ebddd mass_properties: the filleted Block's walls are exact on shelldrop1's route
63d0ac61 shell_check: law V, the cone's angle bound as one triangle with a true proof
e7cdb4c5 shell_check: law V, the generator runs one way on every span
8f323b90 shell_check: law V, the axis shift and tilt in the cone's angle bound
c57bba3b shell_check: law V, a plane against a plane over the whole face
```
The four `shell_check` commits touch only `vendor/csg_brep_model/src/ops/shell_check.rs` (+680/−15 in all); e50ebddd only `app/src/mass_properties/about/walls.rs` (+4).

`git status --short`: empty. The probe files (`zz_r3_tables.rs`, `zz_r3_size.rs`) are removed.

Logs, probes and saved file states are in /private/tmp/claude-501/s/283008210176/scratchpad/opus/shelldrop1-r3/, with the before/after row files `before_*.rows`, `after4_*.rows` and the run logs `run_*.log`.
