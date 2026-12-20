**All five requested runs passed on `ready1` at `ede8fd49`.** Cargo reported 982 passed, 0 failed and 1 ignored across the first four runs. All 39 volumes matched.

Started Sat Dec 19 16:36:51 PST 2026  
Ended Sat Dec 19 17:48:33 PST 2026

## Fixture repair

Commit `ede8fd49` adds the missing linear Pattern name using the fixture at line 147 as the example. On `18ac259f`, this initializer failed to compile with E0063. After the change, `marked_repeats_supersedes_t3_fixes_idle_outer_tag_and_blocks_keep_false` passed. No other fixture needed repair. No assertion, expected value or product code changed.

```diff
diff --git a/crates/engine/tests/absent_original_instance.rs b/crates/engine/tests/absent_original_instance.rs
index 83fe087b..bff5a20c 100644
--- a/crates/engine/tests/absent_original_instance.rs
+++ b/crates/engine/tests/absent_original_instance.rs
@@ -251,2 +251,3 @@ fn marked_repeats_supersedes_t3_fixes_idle_outer_tag_and_blocks_keep_false() {
     let rep = solid_engine::Repeat {
+        name: RepeatName { label: "Linear Pattern 1".into(), kind: RepeatKind::LinearRow },
         operation: solid_engine::RepeatOperation::Pattern {
```

## Runs

Release, offline, one at a time with `CARGO_BUILD_JOBS=4` and `RUST_TEST_THREADS=4`. Seconds include compilation and come from `date`.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Seven app guards | 0 | 49 | 0 | 0 | 68 |
| Whole engine with `--no-fail-fast` | 0 | 490 | 0 | 0 | 625 |
| Seven app filters | 0 | 369 | 0 | 1 | 1803 |
| Nine model targets | 0 | 74 | 0 | 0 | 1674 |
| `tools/gate/volumes.sh` (bodies) | 0 | 39 | 0 | 0 | 91 |

The volume row counts bodies. The script reported 39 compared, 0 not compared, all as recorded.

The app filters were `dimensions::`, `editor_entry::tests::transition::`, `fields::`, `refresh::tests::bar_fit::`, `visit::tests::savehand::`, `combine::` and `patterns::`. Both conflict tests passed by name.

- `a_measure_loses_only_the_solvers_noise_and_the_edit_field_shows_every_stored_digit` showed `19.987654` and preserved the typed `19.98765432109` through JSON round-trip.
- `a_clicked_curve_stores_and_shows_the_rounded_length` stored and showed `19.987654`.

Model passes by target were `copykept` 13, `copysay` 1, `copywords` 4, `hole_copies` 29, `removealone1` 5, `repeat_history` 5, `repeatin1` 6, `repeattoggle1` 5 and `round_part_dimensions` 6.

## Checks not run

The app suite marks `combine::time_row_selection_and_one_box_edit` ignored for controller timing. The full app and model suites and all demos remain for the node. I opened no window, listed no processes and pushed nothing.

## Git

`git log --oneline --first-parent main..HEAD`

```text
ede8fd49 Name the linear Pattern in the absent-original repeat fixture (N-567)
18ac259f Merge branch 'copysay1' into ready1
a25b6ebd Merge branch 'repeattoggle1' into ready1
29ee0398 Merge branch 'dimvalue1' into ready1
```

`git status --short` produced no output.
