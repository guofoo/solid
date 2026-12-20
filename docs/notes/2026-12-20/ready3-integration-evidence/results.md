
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
