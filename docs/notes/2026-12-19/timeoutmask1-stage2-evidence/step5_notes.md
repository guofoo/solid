# Step 5: The command at the door (N-475)

## Why a hidden window cannot reliably hit a > 5 s late refusal on an unmodified release build

1. `MeshEngine::for_command()` runs with `FIRST_ALLOWANCE = 5 s` and `exact.reuse_kept = true`.
2. When a part has already finished its exact build in `DisplayWorker`, `kept::find` reuses the stock in ~0.005 ms, and a modifier refusal (`FinishWidth` on a 25 mm Chamfer: ~3.9 ms; `RecessDiameter`: ~1.3 ms) completes thousands of times under 5 s.
3. If a command runs on an unkept heavy stock (> 5 s CPU, e.g. `cover-6x4.solid` at ~8.8 s or `knob2.solid` at ~16–20 s), the kernel hits a cooperative stop checkpoint inside the stock build at 5 s and stops early for time (`Refinement::TimedOut`, T(b)), before reaching the modifier's validation.
4. For an unmodified binary to return a refusal *after* 5 s without hitting a checkpoint first, the recipe's last checkpoint before validation would have to fall within the ~2–4 ms validation tail immediately preceding 5.000 s of thread CPU (a < 0.1% window sensitive to core frequency).

## Demonstrated at the engine's answer and app door

- `app/src/finish.rs:635`:
  `Err(err) if err.gave_up_for_time() && !pending.repair => None,`
  `Err(err) => return Some(err.message),`
  Only `err.gave_up_for_time()` inserts the modifier row under N-088; any other `Err(err)` returns `Some(err.message)` and creates no row.
- `app/src/patterns.rs:1019`:
  `let wait_for_display = self.doc.cylinder_hole(body).is_some() && result.as_ref().err().is_some_and(BuildError::gave_up_for_time);`
  Same gate for radial Hole patterns.
- Before T(a), a late 25 mm Chamfer refusal (`FinishWidth`) was replaced in `exact_until` by `Refinement::TimedOut` -> `BuildError::out_of_time()` (`gave_up_for_time() == true`), causing `finish.rs:635` to insert a broken Chamfer row.
- After T(a), `late_chamfer_refusal_does_not_report_gave_up_for_time_at_the_command_door` (`crates/engine/tests/timeoutmask.rs`) and `late_exact_answers_table_keeps_body_refusal_and_input_error_across_allowances` (`crates/engine/src/mesh_engine.rs`) verify that when the 25 mm Chamfer refusal finishes after its allowance, the engine returns `Err(InvalidFeature(FinishWidth))` with `"The face is 20 mm wide beside this edge. A 25 mm chamfer needs 25 mm."` and `err.gave_up_for_time() == false`, so `finish.rs:635` refuses the command and inserts no row.
