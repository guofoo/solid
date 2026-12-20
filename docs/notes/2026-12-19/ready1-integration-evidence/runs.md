## Runs

Release, offline, one at a time with `CARGO_BUILD_JOBS=4` and `RUST_TEST_THREADS=4`. Seconds include compilation and come from `date`.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Seven app guards | 0 | 49 | 0 | 0 | 501 |
| Whole engine with `--no-fail-fast` | 101 | — | — | — | 54 |

The engine emitted no test results. One test target failed to build. The guards covered `tests::seam::`, `tests::clocks::`, `tests::temp_places::`, `tests::sources::`, `tests::new_features::`, `tests::window::` and `tests::demo_lines::`. The sources group includes `senders` and `copy_words`.

**Not run after the stop**

- Remaining app filters from the diffs were `dimensions::` (including `ask_ends` and `ask_table`), `editor_entry::tests::transition::`, `fields::`, `refresh::tests::bar_fit::`, `visit::tests::savehand::`, `combine::` and `patterns::`. Neither conflict test ran. The clicked value remains unverified.
- Model targets were `removealone1`, `repeatin1`, `repeattoggle1`, `copykept` (including `records`), `copysay`, `copywords`, `hole_copies` (including `review_r` and `two_cuts`), `repeat_history` and `round_part_dimensions`.
- `tools/gate/volumes.sh` did not run.

The full app and model suites, all demos, live windows and process listing were outside this run. I counted the viewport test in the inventory and did not run a separate viewport suite. No requested table cell required a window. No sandbox refusal occurred.

