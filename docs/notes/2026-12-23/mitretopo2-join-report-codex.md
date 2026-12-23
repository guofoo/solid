# `mitretopo2`, the join round with the batch `ready22z`: the report (Codex), 2026-12-23

Saved by the architect from the engineer's `report-j.md`, word for word (the Shell cutter's Codex engineer, resumed in its session with the sandbox on; 2026-12-23 07:10 to 07:41). The head is `007652214`, a merge of `bc23d1ec1` and `125aaa394`. Checked by the architect: against git's own join of the two (tree `66b33722`) the merge commit changes `crates/model/tests/shell_flush/main.rs` alone, 13 lines in and 6 out. Decisions N-746 and N-749.

---

Joined and green at `007652214`. All 76 model tests, 30 engine tests and 58 source guard tests passed. Across the 70 `shell_flush` rows, 65 exact builds and four triangle builds were within step. Only the 0.01 mm wall was refused.

## Four rows before the pins moved

Volumes are in mm³ and areas in mm². Parentheses give the written step. Each pair of raw and plane values is followed by the signed difference, raw minus planes.

| Shape | Slope | Wall mm | Written V (step) | Written A (step) | Raw V | Plane V | ΔV | Raw A | Plane A | ΔA |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Single | 0.01 | 0.05 | 2350 (10) | 93950 (1) | 2347.9981231483785 | 2347.998123148107 | 2.715e-10 | 93949.92527567034 | 93949.92527567034 | 0 |
| Single | 0.05 | 0.05 | 2300 (100) | 93387 (1) | 2333.94786912847 | 2333.9478691281984 | 2.715e-10 | 93387.9235035039 | 93387.92350350393 | -2.91e-11 |
| Draft | 0.25 | 0.05 | 2000 (100) | 81080 (10) | 2026.3455803344186 | 2026.345580334426 | -7.276e-12 | 81084.74461754897 | 81084.74461754897 | 0 |
| Draft | 0.25 | 1 | 39800 (100) | 80360 (10) | 39875.11362124759 | 39875.1136212477 | -1.091e-10 | 80367.93787920085 | 80367.93787920086 | -1.455e-11 |

All four used triangles and passed the seam endpoint checks. Construction B, `layers::seam::flush`, checks for 11 faces, only the bottom open, three single-ring levels, a rectangular base and boss, the flush shoulder outline and all eight side supports. Here the slope is positive, the inset boss survives inside the inset roof and the seam rises strictly within the boss height. Each four-plane corner splits into two triple intersections joined on the slope. On N-737(c)(1) the old exact route wrote 2348.053 against 2347.998. The join uses the triangle result in the first row.

## Pins against the automatic join

```diff
diff --git a/crates/model/tests/shell_flush/main.rs b/crates/model/tests/shell_flush/main.rs
index 185f7fdfd..16735a9ca 100644
--- a/crates/model/tests/shell_flush/main.rs
+++ b/crates/model/tests/shell_flush/main.rs
@@ -16,14 +16,13 @@ enum Route {
 }
 
 fn expected(c: Case) -> Route {
-    const CORNERS: &str = "The shell's inner corners could not be verified. Try a thinner wall or change the shape near the corners.";
     match c.shape {
         Shape::Single if c.wall == 0.01 => {
             Route::Refused("A Shell wall must be 0.05 to 100000 mm. This wall is 0.01 mm.".into())
         }
-        // The triangle route cannot certify these mitres under law M.
-        Shape::Draft => Route::Refused(CORNERS.into()),
-        Shape::Single if c.slope == 0.01 || c.slope == 0.05 => Route::Refused(CORNERS.into()),
+        // The triangle cutter splits both four-plane corners at the inset seam.
+        Shape::Draft if c.slope == 0.25 && (c.wall == 0.05 || c.wall == 1.) => Route::Triangles,
+        Shape::Single if c.wall == 0.05 && (c.slope == 0.01 || c.slope == 0.05) => Route::Triangles,
         _ => Route::Exact,
     }
 }
@@ -82,6 +81,14 @@ fn check(cases: Vec<Case>, expected_counts: [usize; 6]) {
                 Route::Refused(error.message)
             }
             Ok(mesh) => {
+                if expected(case) == Route::Triangles {
+                    assert!(
+                        (mesh.volume - hand[0]).abs() < 1e-6 && (mesh.area - hand[1]).abs() < 1e-6,
+                        "{case:?} integrals {} {} expected {hand:?}",
+                        mesh.volume,
+                        mesh.area
+                    );
+                }
                 let readings = [mesh.shown_volume(0.), mesh.shown_area(0.)];
                 let steps = readings.map(|r| shown_step(r.error));
                 let written = readings.map(|r| {
@@ -126,10 +133,10 @@ fn check(cases: Vec<Case>, expected_counts: [usize; 6]) {
 
 #[test]
 fn a_step_at_a_slope() {
-    check(cases::reduction(), [47, 0, 0, 0, 0, 3]);
+    check(cases::reduction(), [47, 0, 2, 0, 0, 1]);
 }
 
 #[test]
 fn different_histories_and_related_corners() {
-    check(cases::related(), [18, 0, 0, 0, 0, 2]);
+    check(cases::related(), [18, 0, 2, 0, 0, 0]);
 }
```

## Take-out

I removed only the call to `seam::flush` at `crates/engine/src/shell/mitres/layers.rs:73`. Both tests failed on exactly the four rows above. All four returned “The shell's inner corners could not be verified. Try a thinner wall or change the shape near the corners.” The counts reverted to `[47, 0, 0, 0, 0, 3]` and `[18, 0, 0, 0, 0, 2]`.

```text
thread 'a_step_at_a_slope' (344424087) panicked at crates/model/tests/shell_flush/main.rs:126:5:
```

After restoration, both tests passed again on the clean merge.

## Runs

All starts are on 2026-12-23 PST. Elapsed seconds come from `date`. Cargo ran in the foreground, release and offline, with four build jobs and four test threads. The temporary probe used a 3,600 s CPU limit and `MeshEngine::build_within` with 120 s per build. Commands and logs are in `j-runs.tsv` and `j-*.out` / `j-*.err`.

| Start | Run | Exit | Result | Seconds |
|---|---|---:|---|---:|
| 07:11:31 | Temporary probe | 101 | 0 ran, one extra format placeholder | 8 |
| 07:12:50 | Corrected probe before pins | 0 | 1 passed, 4 rows | 1 |
| 07:13:26 | `shell_flush` on merge | 0 | 2 passed | 21 |
| 07:14:03 | `shell_flush` take-out | 101 | 2 failed as expected | 35 |
| 07:14:45 | `shell_flush` restored | 0 | 2 passed | 34 |
| 07:15:19 | Seven other model suites | 0 | 74 passed | 583 |
| 07:25:02 | Engine `--lib shell::` | 0 | 13 passed | 3 |
| 07:25:05 | Engine `shell_far` and `shell_flat` | 0 | 17 passed | 830 |
| 07:38:55 | N-551 source guards | 0 | 58 passed | 62 |

The seven other model suites passed as follows.

| Suite | Passed | Test seconds |
|---|---:|---:|
| `chamfer_runs` | 19 | 43.98 |
| `shell_corners` | 7 | 126.71 |
| `shell_documents` | 30 | 362.26 |
| `shell_mitres` | 5 | 40.84 |
| `shell_walls` | 3 | 0.17 |
| `topo_far` | 1 | 0.11 |
| `topo_sections` | 9 | 2.55 |

`shell_far` passed 2 in 62.10 s and `shell_flat` passed 15 in 766.16 s. The guards passed 6 in `seam`, 2 in `clocks`, 7 in `temp_places`, 29 in `sources`, 7 in `new_features`, 5 in `window` and 2 in `demo_lines`.

## Scope and head

All requested runs completed. The node owns the whole crates. I left round 3 stopped and the far experiment for `mitrefar1`. I started no app, window or demo.

One local merge commit on `mitretopo2`, `007652214ee5dd211c2e9929d36233c3919db1d0`, has parents `bc23d1ec1` and `125aaa394`. Against Git’s automatic join `66b337227b5239deb8ade6d436b5b460a6d08f67`, only `crates/model/tests/shell_flush/main.rs` changed. No engine edits remain.

`git status --short` returned no output. Nothing of mine is still running.
