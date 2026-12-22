# `chamfersize1`, round 8: the engineer's report (Opus), 2026-12-20

The engineer's hand-back of 2026-12-20 (its last run ended 18:26), verbatim. Saved by the
architect on 2026-12-22 at 02:05; the session stood idle between.

---

chamfersize1, round 8: hand-back. Branch chamfersize1 in /Users/edwardtan/git/solid-new/.worktrees/new/agyC. Head f8adcb64. All times are PST on 2026-12-20, from `date`.

## My own findings first

1. **Steep Loft, Lateral pick, Size 1, at the origin: link 2 cuts 12% too much.** On STEEP stock (16×8 to 50×42, h 40), link 2 removes 11.910 against a hand figure of 10.630. At the turned place it removes 10.69. The truth is inside the allowance, but the gap is larger than in any other group. I pinned it in `KNOWN_OVER` in crates/model/tests/chamfer_runs.rs at a 15% tolerance, with a comment. It is still open.
2. **Link 3 is restricted to one refusal.** It runs only when the kernel refuses because the angle varies (`as_before_allowed` in mesh_engine.rs). The reason: probe (a), a returning trim refused after the blend, would otherwise have been built "as before" by the rolling ball. T8 below shows this.
3. **Link 2's own check for a cut on fewer edges was never needed by a measured row.** In round 7, every "fewer edges" result came from the plain fallback, not from link 2. The check (`cuts_whole_run`) is held by a unit test only. T2 shows this: it breaks no model row.
4. **Rule breach.** A facade `cargo build` at 15:01:54–15:01:58 overlapped my probe of main in chamferM.
5. **The kernel's whole crate cannot be run from a worktree.** `cargo test --manifest-path vendor/csg_brep/Cargo.toml` exits 101 in 0.04 s with "current package believes it's in a workspace when it's not". The kernel is unchanged against main 1dd37cb9. Per your note, the facade's and the kernel's whole crates go to the Mac mini, so I did not run the kernel crate here.

## The break as measured, and your reading

Measured on round-7 code; near-fit sizes are 1.95 to 1.999:
- Loft, scales 0.37 and 1: breaks from 1.95.
- Loft, scales 2.3 and 10: breaks from 1.97.
- Lean: breaks from 1.95 at every scale.
- Taper: half fail at 1.97; all fail from 1.99, as on main.
- BoxLoft: exact up to 1.97; fails from 1.99, main too.

Every link-2 failure is "The N mm chamfer could not be closed as a solid body." (2142 rows).

**Your chord reading did not hold.** The break is not at R−S = 0.05:
- Scale 0.37 still builds at R−S = 0.037.
- Scale 10 breaks at R−S = 0.3.
- Runs at chord 0.05, 0.02 and 0.01 move the break very little, and not steadily in one direction.

## The chain, link by link

The chain is `chamfer_chain` in crates/engine/src/mesh_engine.rs, called from the Chamfer arm of `lower()`.

1. **Link 1, exact at Size:** unchanged. A refusal returns `exact_stock_preview(solid, why, stop)` with the kernel's sentence (`chain_reason`).
2. **Link 2, triangles at Size on the kernel's triangles of the body before the Chamfer:** `Exact::chamfer_run` (crates/engine/src/exact.rs) together with `blend_checked`. Since 17ae46f6 it returns a cut only when `run.is_some_and(|run| cuts_whole_run(...))`. `cuts_whole_run` samples every run polyline every max(0.25·S, total/400). It skips 0.3·S from open ends, at most 0.45 of the total. It needs a BVH closest distance of at least 0.1·S. A cut on fewer edges goes on to link 3.
3. **Link 3, the kernel's own rolling ball, asked by name:**
   - Facade: `ops::chamfer_as_before` and `Engine::chamfer_as_before`, via `Want::ChamferAsBefore`.
   - Engine: `Exact::chamfer_as_before`. It runs `check_blend_bounds`, the composite `finish_volume` and `shell::closed`.
   - The reason is `CHAMFER_AS_BEFORE`: "…built as before: set back by less than its size where its faces meet at more than a right angle, and by more where they meet at less."
   - It runs only for the varying-angle refusal (CHAMFER_SIZE_REFUSALS[0]).
4. **Link 4, failure:** `chamfer_chain` returns Err. The caller then builds the plain `build_preview` in triangles, as main does where its exact build fails.

## Link 3's allowance, and why it is true

The allowance is |removed| · max(1, 1.5·T_hi − 1, 1 − 0.5·T_lo), where T = tan²(a/2) and `a` is the angle inside the part, taken over the least and most angles the facade measured along the edges. The code is `as_before_allowance`.

- The rolling ball sets each rail back S/tan(a/2). The cut at Size sets it back S.
- On flat faces the cross-sections are similar triangles, so the cut at Size removes exactly T times what the ball removes.
- I allow the run's bend and its ends to move that ratio by up to ±50%. The truth then lies in removed·T·[0.5, 1.5], and its distance from what is shown is at most removed·max(1.5T−1, 1−0.5T).
- The floor of 1·|removed| covers right angles, where T = 1.
- The facade test checks the setback against S/tan(a/2) at 60, 90, 120 and 135°.
- Measured: the largest |shown − truth| / allowance in any group is 0.354 (Steep, link 3). Link 3's volume is within 1.96 (normalized) of main's exact volume.

## The four counts, near-fit rows

These are the rows main builds exact: 2450.

| Count | Before (round-7 head) | After (final head) |
|---|---|---|
| Exact on both | 441 | 441 |
| Whole at Size | 829 | link 2 whole 714, link 3 whole 1295 |
| Fewer edges | 332 | 0 |
| Failed where main builds | 848 | 0 |
| Truth outside | 78 | 0 (all 2009 non-exact rows inside) |

- **Rows where main fails:** before, the head failed 1132 and gave "about" on 4. After, the head builds 356 of them (352 by link 3, 4 by link 2 or 4), all whole with the truth inside, and fails 780.
- **Rows where main gives "about":** after, 15 are not whole with the truth outside, identical to main's own result (for example Loft.fb bottomX at 1.9999). Before, there were 36.
- **Sizes 1 and 1.8:** 1232 rows main builds exact. 329 are exact on both, 903 are link 2 whole with the truth inside, 0 fewer, 0 failed. The 112 rows where main gives "about" are "about", whole and inside on the head.
- **Near-fit rows in chamfer_runs.rs:** Loft, Lean, Taper, Steep, mirror-and-pattern, and the reviewer's rows plus 1.99 with a Hole after. Each asserts the route, that every edge is cut, the truth inside the figure and the reason's words. The `Want` enum and the `MAIN_FAILS` list (17 entries) hold what is expected.

## Take-outs (T1–T8 on d1273ef8; F1–F2 on f8adcb64), every one red on content

| Take-out | What was removed | What failed |
|---|---|---|
| T1 | Link 2 | 5 tests fail; chamfer_runs.rs:436 "48 bad rows" ("took AsBefore where AtSize is wanted"); 611 "10 bad rows" |
| T2 | `cuts_whole_run` made to return true | mesh_engine.rs:1477 "the stock is not cut" (unit test `a_cut_on_fewer_edges_than_its_run_is_not_the_runs_cut`) |
| T3 | Link 3 | 6 tests fail; chamfer_runs.rs:491 "54 bad rows" and "48 bad rows" ("failed (…varying…) where main builds"); the mirror test fails at 546 with StalePick |
| T4 | Allowance reduced to `removed` | chamfer_runs.rs:491 "26 bad rows" ("shows 1864.416834 +- 1.093193, the truth 1863.280524 outside") |
| T5 | Copying the kernel normals | chamfer_runs.rs:570 "6 bad rows" ("Bottom size=1 mirror: shows 21701.319254 where twice the body's is 21743.332100") |
| T6 | `FinishRun` | chamfer_runs.rs:436 "48 bad rows" ("the run as built is None"); 656:41 "size 1: no run in []" |
| T7 | The reason swap | chamfer_runs.rs:491 "96 bad rows" and "86 bad rows"; 611 "12 bad rows" ("took AtSize where AsBefore is wanted") |
| T8 | The `as_before_allowed` gate | engine tests/chamfer_size.rs:1176 "probe (a) expected post-blend rail refusal, got \"The exact kernel cannot keep this Chamfer … built as before…\"" |
| F1 | The refusal in `chamfer_as_before` | facade tests/chamfer_size.rs:259 "rim + seam err = blend::fillet_executive::p2: upstream status 1007"; ops.rs:1200 (lib test) "blend::fillet_executive::p2: upstream status 1007" |
| F2 | `read_whole = false` at the zero normal | ops.rs:1267 "a target read in part must say so"; the lib refusal test fails at ops.rs:1202 with the blend's error |

## The three smaller things: all done

- **(a)** The R=2, S=2 row in engine tests/chamfer_size.rs is now a lazy `answer()`. It accepts only "failed: The 2 mm chamfer could not be closed as a solid body." or "about: the exact surface failed its triangle check". The over-R row accepts only the exact fit-refusal sentence.
- **(b)** Kernel normals now move through Placed, Mirror and Pattern, by `moved(mesh, rows)`. One body reads 10871.666050 ± 24.600954 and two read 21743.332669, against 2× = 21743.3321. T5 holds it.
- **(c)** Properties says "…Chamfer 1 runs on from it round the edges tangent to it: 3 edges, 48.054 mm in all", through the engine interface (`FinishRun` → `mesh.finish_runs`). Test: `properties_say_how_far_a_chamfer_built_about_runs_on`, at Sizes 1 and 1.99.

## The changelog's sentences, now true

The saved-part passage and the Still-open bullet are rewritten:
- links 2, 3 and 4 are described in plain words;
- the allowance is given in words;
- the bullet says that on the Lofts measured (16 × 8 to 30 × 15, leaning, tapered, steep; Sizes 1 to 1.999, four scales, three places, every pick) "the Chamfer fails only where the build before this version failed";
- link 4 is "as on `main` where its exact build fails".

## Vendor changes, in commits of their own

- **2ddead93** adds `ops::chamfer_as_before`, `Engine::chamfer_as_before` and `Want`/`Answer::ChamferAsBefore`, with the facade test `a_chamfer_as_before_sets_back_size_over_tan_half_the_angle`.
- **f8adcb64** answers your read of 2ddead93 (N-085):
  - `ChamferTarget.read_whole` is set to false when a zero-length normal ends the samples early. `chamfer_prepare` (the other caller) keeps its behaviour.
  - `chamfer_as_before` refuses with `CHAMFER_UNTARGETED_REFUSAL`, before the blend, on any edge that gives `Ok(None)` or was read in part.
  - Tests:
    - `tests/chamfer_size.rs::a_chamfer_as_before_refuses_an_edge_it_cannot_read`: cylinder rim with its seam; the body's volume is unchanged.
    - `ops::chamfer_verdict_tests::a_chamfer_as_before_refuses_an_edge_read_in_part`: a box edge beside a face whose normal vanishes at the first sample, picked with an edge that is read whole.
    - `zero_normal_sample_keeps_target_and_unmeasured_face_is_refused` now also asserts `!read_whole`.
  - Your optional remark is taken as `a_chamfer_read_as_before_keeps_nothing`. On a frustum's top rim, the read answers the ball's volume and the angle π − atan 2. After the read, the stock still answers πh/3(R² + Rr + r²), and the Chamfer's own step still removes the Pappus figure at Size (108.254932147).

**Can the engine pass either case?** None that I could find, so the refusal stays as the guard:
- `select_edges` (facade engine.rs:1825) passes non-smooth edges by filter, and by name only edges between two named faces.
- On a closed solid such an edge has two loop uses, two surfaces and two trims, so `Ok(None)` cannot come from it. A cylinder's seam is smooth, so no filter picks it.
- A face without a surface does not come out of a kernel build.
- For the read-in-part case I ran a scratch probe of 77 sharp edges of revolves (triangle to the apex, upside down, diamond, rectangle on the axis; at 90, 180 and 270°), including edges that end at a cone's apex. None was refused as untargeted: every one was read whole and reached the blend. The blend itself failed on all of them, and `chamfer_measured` fails the same way.

## Every run (release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time)

| Run | Code | Times | Exit | Passed / failed / ignored | Seconds |
|---|---|---|---|---|---|
| chamfer_runs, before (new table on e8f9239a's engine and vendor) | e8f9239a | 15:28:34–15:29:05 | 101 | 2 / 10 / 0 | 16.2 |
| chamfer_runs, after | d1273ef8 | 15:24:14–15:24:43 | 0 | 11 / 0 / 0 | |
| properties test | d1273ef8 | 15:28:13–15:28:17 | 0 | | |
| engine chamfer_size | | 15:23:55–15:24:08 | 0 | 12 / 0 / 0 | |
| facade chamfer_size, new test | | 15:23:02 | 0 | 1 / 0 / 0 | |
| engine whole crate, 52 binaries | 2544f4d4 | 15:29:12–15:36:22 | 0 | 525 / 0 / 0 | 429.6 |
| engine whole crate, 52 binaries | 17ae46f6 | 16:23:56–16:31:52 | 0 | 525 / 0 / 0 | 475.8 |
| chamfer_runs | 17ae46f6 | 16:31:52–16:32:20 | 0 | 12 / 0 / 0 | 28.0 |
| tracked parts with a Chamfer | 17ae46f6 | 16:32:20–16:38:14 | 0 | 237 parts, identical to round 7's head | |
| tools/gate/volumes.sh | 17ae46f6 | 16:38:14–16:39:21 | 0 | 39 compared, all as recorded | 66.7 |
| facade whole crate, 15 binaries | 2ddead93 | 15:44:44–16:23:18 | 0 | 67 / 0 / 10 | 2313.2 |
| facade chamfer_size file | f8adcb64 | 16:39:36–16:39:48 | 0 | 16 / 0 / 0 | 9.2 |
| facade lib `chamfer_verdict_tests` | f8adcb64 | 16:40:07 | 0 | 6 / 0 / 0 | |
| take-outs F1, F2 | | 16:40:19–16:40:25 | | red as listed above | |
| engine chamfer_size | f8adcb64 | 16:40:46–16:41:08 | 0 | 12 / 0 / 0 | 22.4 |
| engine lib unit test `a_cut_on_fewer` | f8adcb64 | same run | 0 | 1 / 0 / 0 | |
| chamfer_runs | f8adcb64 | 16:41:08–16:41:30 | 0 | 12 / 0 / 0 | 21.8 |
| tracked parts with a Chamfer | f8adcb64 | 16:41:30–16:46:15 | 0 | 237 parts, 0 lines differ from main's | |
| tools/gate/volumes.sh | f8adcb64 | 16:46:15–16:47:21 | 0 | 39 compared, all as recorded | 65.7 |
| app, see below | f8adcb64 | 16:47:27–17:00:49 | 0 | 98 / 0 / 0 | 801.4 |
| reachability probe (scratch test file, removed after) | | 17:01:00–17:01:02 | 0 | | |
| model whole crate, 110 binaries | f8adcb64 | 17:01:24–18:26:19 | 0 | 981 / 0 / 4 | 5094.9 |

- Main's side of the tracked-parts comparison is round 7's chamferM run, which is still valid: main is unchanged at 1dd37cb9.
- The app run filters were `mass_properties::`, the seven guards and `finish::reach_table::`. The count I read before starting it was 0.
- Round-8 near-fit probes (on chamferM, main): near-final 15:36:34–15:40:54, exit 0; class-final exit 0; class-main exit 0, and chamferM was left clean.

## Not run

- The facade's whole crate on f8adcb64, and the kernel's whole crate. Per your note these go to the Mac mini with head f8adcb64. The kernel is unchanged against main.
- The engine's and model's whole crates after f8adcb64 count only partly as a check of the vendor change: the model crate ran on f8adcb64 (green above), but the engine's whole crate last ran on 17ae46f6. On f8adcb64 only the engine's Chamfer tests ran (chamfer_size and the lib unit test).

## `git log --oneline --first-parent e8f9239a..HEAD`

```
f8adcb64 Facade: chamfer_as_before builds only on edges read whole (architect's read of 2ddead93, decision N-640)
17ae46f6 Link 2 returns only a cut whose whole run it checked; lower_tool's doc back on lower_tool
2544f4d4 chamfer_runs: Properties says how far a Chamfer built about runs on (3 edges, 48.054 mm), at Size 1 (link 2) and 1.99 (link 3)
d1273ef8 A Chamfer the kernel refuses at Size is built by the first that can of its chain (decision N-640)
2ddead93 Facade: ask by name for a Chamfer as the kernel built it before it kept Size (decision N-640)
```

## `git status --short`

Empty in agyC. chamferM is clean, at 1dd37cb9. None of my runs is left running.

Logs are in /private/tmp/claude-501/s/283008210176/scratchpad/opus/chamfersize1-r8/ (takeouts/T1–T8.log, ftake-F1.log, ftake-F2.log, model-crate.log, app.log, final.out, after.out, reach-cases.txt).
