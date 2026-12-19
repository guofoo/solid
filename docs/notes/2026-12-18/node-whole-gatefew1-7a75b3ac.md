# Whole run of trial/gatefew1-main (7a75b3ac) on the devhub node, 2026-12-18

The node's figures (macmini-m416-0315, Apple M4, rustc 1.100.1; 8 jobs, 8 test threads), lease L2073, lane offload-b, granted about 17:44, ended 18:40.
Trial: gatefew1 971f7e56 merged with main 095f0194 (main's code 091c1645).

```
exit=0 seconds=3301
test result: ok. 1458 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 2457.12s
test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.66s
volumes: 39 bodies compared, 0 not compared, all as recorded
volumes: needed more than the first 5 s of CPU (this run):
  crates/model/tests/fixtures/by-hand-5/cover-fresh-hole-timeout.solid | Mirror 3 #15
  crates/model/tests/fixtures/by-hand-5/knob-hole-timeout.solid | Hole 1 #13
  crates/model/tests/fixtures/knob2.solid | Circular Pattern 1 #13
  tools/gate/parts/knob2.solid | Circular Pattern 1 #13
volumes: 78.6 s of CPU (user and system, the whole test process)
demos: 34 passed, 0 did not
whole: app=0 build=0 volumes=0 demos=0
```

Ignored tests, as the run printed them:
```
test combine::time_row_selection_and_one_box_edit ... ignored, controller timing on a release build
test parts::replacements::time_bracket_replacement_with_a_picked_face_and_edge_and_section ... ignored, manual release timing
test result: ok. 1458 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 2457.12s
test time_sketch_dimension_and_drag ... ignored, manual hidden-window release latency
test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
test demo_sketches_agree_with_the_reference_solver ... ignored, replays every release demo on the hidden GPU window
test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.66s
```
