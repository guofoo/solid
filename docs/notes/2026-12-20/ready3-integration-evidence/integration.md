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
