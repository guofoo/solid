Started Sun Dec 20 04:43:01 PST 2026  
Ended Sun Dec 20 05:40:47 PST 2026

**Ready for hand-back at `4aed701b`.** All three gates passed. The final runs recorded 707 tests passed, zero failed and one ignored. All 39 bodies matched.

## Integration

On `ready3` at `4aed701b`, I merged `timeoutmask1` (`b4852701`) in `4f29fb50`, `sweepdoubt1` (`45c89db1`) in `c00fb3fd`, then `freeread1` (`b1fa2792`) in `2670aa83`. The base was `1f86f11a` with `mirrorframe1` and `entryomit1`. I left `chamfersize1` out.

Only the first and third merges conflicted in `CHANGELOG.md`, where I kept all wording, retained the base’s copy of the byte-identical sketch entry and `rollwalk1` bullet once, and preserved the timeout and Sweep additions (+20 and +31 lines, zero deletions, no markers).

The initial engine build failed before tests ran. Rust reported E0063, missing field `name` in initializer of `repeat::Repeat`, at `crates/engine/src/mesh_engine.rs` lines 1326 and 1905. Both were new `timeoutmask1` fixtures in `mod tests`. I copied the base’s adjacent linear pattern name into each. Neither test asserts on the name. No product code or assertion changed.

```diff
23ee41a3  late_exact_answers_table_keeps_body_refusal_and_input_error_across_allowances
@@ -1334,0 +1335 @@ mod tests {
+            name: crate::RepeatName { label: "Linear Pattern 1".into(), kind: crate::RepeatKind::LinearRow },
4aed701b  named_repeated_holes_budget_expiring_before_final_attempt_report_timeout_not_cancelled
@@ -1914,0 +1915 @@ mod tests {
+                name: crate::RepeatName { label: "Linear Pattern 1".into(), kind: crate::RepeatKind::LinearRow },
```

## Shared files

- `crates/engine/src/exact.rs` retains the base’s `recipe::supported_length`, `origins.record_face_origins` and `Makers::from_build`. The timeout branch adds `Exact::timed_out()` and test-only `worker()`.
- `crates/engine/src/mesh_engine.rs` retains the base’s `spread` handling in `lower` and named pattern fixture. Sweep passes `&mut picks.tangent` into lowering. `BuildPicks` has both fields, the seven-part cache key ends in `picks.spread.key(), tangent_key`, and facets receive both `finish` and `tangent`. The timeout branch’s `BuildBudget`, `finish_attempt()`, worker and deadline checks, display and `Engine` paths, `attempt_exact` and 11 additional tests all remain.
- `app/src/combine.rs` keeps all three base test changes for copy and drill descriptions. `freeread1` makes the waiting error optional, checks pending support history for free sketches and planes, and uses the cause’s history row when present.
- `app/src/tests/sources.rs` keeps both rows in `every_reader_of_a_tap_count_is_known`. The base’s `app/src/dimensions/ask_table.rs` has 1 reader and `freeread1` raises `app/src/editor_entry/tests.rs` from 4 to 6. I counted 1 and 6 in the merged sources.

## Tree gates

1. `HEAD:vendor` and `b4852701:vendor` both equal `4a764122991bc3010421f3da48ce7e9ad544f127`.
2. The diff against `1f86f11a` for `docs/`, `demos/`, `AGENTS.md` and `tools/` excluding `tools/gate/volumes.txt` exited 0. That file matches `45c89db1` at `00331b899b09ca1cc22a520307022f0ba139a683`. Only the handle’s Sweep row changed.
3. I used each short merge ID with `^1` and the branch name for `git merge-tree --write-tree`. Both exit 1 results were changelog-only conflicts. The diff and stats exclude the changelog.

| Merge | Git tree | Merge-tree exit | Diff exit | Files | Added | Deleted |
|---|---|---:|---:|---:|---:|---:|
| 4f29fb50 | `508501a2c6713a5a37a5b997a3beb117e2222099` | 1 | 0 | 5 | 1203 | 21 |
| c00fb3fd | `66590689af95e39f6a63d48cddc4781badbda19b` | 0 | 0 | 11 | 871 | 31 |
| 2670aa83 | `d2e82f4915cf3284774262c173630f6d05497b4d` | 1 | 0 | 4 | 190 | 13 |

## Test names

I compared `#[test]` function names including multiplicity. Every name was present. Counts on each intermediate merge also matched the final head. Full lists are in `names-final.txt` beside the report.

| File | Side | Tests | Present |
|---|---|---:|---:|
| mesh_engine.rs | base, sweepdoubt1, freeread1, each | 6 | 6 |
| mesh_engine.rs | timeoutmask1, ready3, each | 17 | 17 |
| combine.rs | base, all three branches and ready3, each | 31 | 31 |
| tests/sources.rs | base, sweepdoubt1, ready3, each | 11 | 11 |
| tests/sources.rs | timeoutmask1, freeread1, each | 9 | 9 |

## Release runs

All commands ran offline, one at a time, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Seconds are wall time from `date`. The volume row counts bodies matched, different and unexamined.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Engine, initial compile | 101 | — | — | — | 18 |
| Engine, whole crate with `--no-fail-fast` | 0 | 507 | 0 | 0 | 392 |
| Facade `deadline_tests` | 0 | 4 | 0 | 0 | 903 |
| Model `sweep_measures` | 0 | 8 | 0 | 0 | 75 |
| Model `loftnames` | 0 | 4 | 0 | 0 | 5 |
| Model `projection_history` | 0 | 4 | 0 | 0 | 4 |
| `tools/gate/volumes.sh` | 0 | 39 | 0 | 0 | 300 |
| Seven app guards, once | 0 | 49 | 0 | 0 | 144 |
| App `mass_properties:: sections:: editor_entry:: combine::` together, once | 0 | 131 | 0 | 1 | 1512 |

Both prior failures, `interpolated_lofts_and_exact_twins` and `review_bq_saved_files`, passed, as did `freeread::interim_read` and `freeread::selection_read`. The app build warned about `makepad_os` and an unused `show_number` import.

**Not run** — The harness ignored `combine::time_row_selection_and_one_box_edit` for controller timing. The whole model, app, facade and kernel suites, including the separate `exact_profiles` target, were outside this run. No app window, GPU check, demos or process listing. No requested check was skipped.

## Local history

`git log --oneline --first-parent 1f86f11a..HEAD`

```text
4aed701b Name the linear pattern in the repeated hole timeout fixture
23ee41a3 Name the linear pattern in the late exact answer fixture
2670aa83 Merge freeread1 into ready3
c00fb3fd Merge branch 'sweepdoubt1' into ready3
4f29fb50 Merge timeoutmask1 into ready3
```

`git status --short` produced no output. The worktree is clean. Nothing was pushed.
