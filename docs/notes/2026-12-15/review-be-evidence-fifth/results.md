
## 6. Taking out the repair

I removed only `|| (linear && row > 0)` in a private archive of the trial. Both earlier tests passed, including all 555 original cells. Two tests failed on content. The 3340-cell table reported **260 failures**, all Off. The 2 × 2, 2 × 3, 3 × 2 and Mirror of a grid contributed 40, 80, 60 and 80. Each pick contributed 52. Notice and Properties each failed 65 times immediately and 65 after reopen. There were 100 each saying 201 and 202, and 20 each saying 203, 401 and 402. The toggle regression failed row 2 columns 1 and 2. See `ordinal.diff`, `cut.out` and `faults.txt`.

I compared the restored source byte for byte with the trial, then ran `rim_words.rs` on the restored code, with `trial-control/hole.solid` beside it as `hole.solid`. The new test failed on “copy 5 of Hole 1” in selection, Properties and the serialized description, after checking the hand volume. See `rimtest.out`.

## 7. Runs

Release, offline, CARGO_BUILD_JOBS=4 and RUST_TEST_THREADS=4. One heavy run at a time. The windows ran alongside the app tests as requested. The wall seconds below come from date in `times.txt`. See `start.txt` for literal commands, including every filter and driver argument. Gates report bodies and demos.

| Trial command | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | built | 0 | 0 | 16 |
| `cargo test --release --offline -p solid --no-fail-fast` | 1363 | 10 | 4 | 10458 |
| `cargo test --release --offline -p solid-model --test gridwords -- --nocapture` | 4 | 0 | 0 | 511 |
| `cargo test --release --offline -p solid-model --test loftcopies -- --nocapture` | 3 | 0 | 0 | 74 |
| `cargo test --release --offline -p solid-model --test loftsides -- --nocapture` | 4 | 0 | 0 | 6 |
| `cargo test --release --offline -p solid-model --test loftnames -- --nocapture` | 4 | 0 | 0 | 2 |
| `cargo test --release --offline -p solid-model --test refsay -- --nocapture` | 1 | 0 | 0 | 34 |
| `cargo test --release --offline -p solid-model --test refgone -- --nocapture` | 32 | 0 | 0 | 355 |
| `cargo test --release --offline -p solid-model --test finish_ties -- --nocapture` | 6 | 0 | 0 | 5 |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | 464 | 0 | 0 | 339 |
| `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 34 | 0 | 0 | 128 |
| `tools/gate/volumes.sh` | 39 | 0 | 0 | 235 |
| `tools/gate/demos.sh` | 34 | 0 | 0 | 1062 |

The first two rows below ran in the archived trial, respectively with the clause removed and restored. The last two ran on the main parent in a separate archive and target.

| Private command | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| `cargo test --release --offline -p solid-model --test gridwords -- --nocapture` | 2 | 2 | 0 | 654 |
| `cargo test --release --offline -p solid-model --test rim_words -- --nocapture` | 0 | 1 | 0 | 7 |
| `cargo build --release --offline -p solid -p solid-remote-client` | built | 0 | 0 | 162 |
| `cargo test --release --offline -p solid -- --exact <the ten fully qualified names in section 2>` | 10 | 0 | 0 | 42 |

The following counts are driver completions and individual hidden windows, with findings as above. A zero driver exit alone does not establish that the words are right.

| Evidence | Command prefix | Clean quits | Exit | Seconds |
|---|---|---:|---:|---:|
| fresh.out | `python3 -uB words.py` | 10 | 0 | 16 |
| replay.out | `python3 -uB switch.py` | 8 | 0 | 18 |
| holes.out | `python3 -uB holes.py` | 5 | 0 | 10 |
| edits.out | `python3 -uB explore.py` | 15 | 0 | 44 |
| deletion.out | `python3 -uB deletes.py` | 8 | 0 | 9 |
| distinguish.out | `python3 -uB distinguish.py` | 5 | 0 | 14 |
| extra.out | `python3 -uB extra.py` | 10 | 0 | 15 |
| rims.out | `python3 -uB rims.py` | 2 | 0 | 6 |
| rimcheck.out | `python3 -uB repeat.py` | 2 | 0 | 5 |
| tagcontrol.out | `python3 -uB control.py` | 2 | 0 | 10 |
| parentcontrol.out | `python3 -uB control.py` | 1 | 0 | 7 |

The first two tag drives for the rim case stopped at the fixed-sketch label and the cut-count suffix respectively. I repeated the full sequence using the observed labels in `control.py`. The first trial drive also sampled the two guide coordinates. The comparison drives clicked only the two actual holes.

## 8. Not run and close

No whole model crate, facade, workspace or whole main app run. The app's four ignored cases stayed ignored (two controller timings, sketch drag timing and the solver demo replay, named in `app.out`). I did not repeat the previous rounds’ unrelated put-backs. A valid circular pattern above 200 could not be created or loaded. I tested both refusals. No requested runnable probe was skipped.

All 68 directly driven windows had a file path, hidden remote mode and private data and locks. Every PID matches a remote quit, exit zero and pgrep check. The demo gate ran as shipped. See `quits.txt`. I removed the private source and target copies. No review job remains. Empty git status at `9853c6b7`, no trial edits or commits.
