# Stage 2 measurements

**Equivalence failed. Hold for the architect.** All 24 measured executions passed, with 232 cells or generated orders in each group. The indexed trace matched for F in the first pair only. Every test differed between the two polling baselines. The settled status and tree matched throughout, including 1,214 settled records per run. The gates still implement the same release rules, but which replies were available together varied. The test can poll several queues or drain several replies in one take (`replies.rs`, `answer_gate.rs::fill_gate`). A wake preserves the opportunity to poll. It cannot reconstruct an earlier run's queue contents.

This affects what the oracle could see. In E, between settled observations 59 and 60, both polling runs showed “Extrude 1 failed. 12 features wait for it” with plain “Extrude 4” and “Sketch 5” at takes 731 and 716 respectively. Wake 1 never showed that count in the interval. Wake 2 showed it with “Sketch 5 (checking)” at takes 748 and 749. See `examples2.txt`. Across the six tests, 27 interval-specific status/tree pairs appeared in both polling runs and neither notice run. Another 34 appeared only in both notice runs. These are differences in observed states, not counts of failed assertions. Scheduling already varies on the baseline. Attribution to the wait alone remains unresolved.

Both repetitions together used **10,790.75 → 5,069.28 CPU seconds** (53.02% less). Unchanged-round and wait CPU was **5,223.453 → 0.295 seconds**. The test threads used 5,601.172 → 33.806 seconds, descendants 5,189.137 → 5,035.080. Exact calls varied from 83,024 to 82,630 across the paired totals, using 5,127.780 → 4,980.021 CPU seconds. All build paths still run. Real time went in opposite directions across pairs and fell 1.88% in aggregate. The measurements apply to these six tests only.

| ID | Status rank | Test |
| --- | --- | --- |
| A | 1 | `refresh::tests::health_table::health_five_failing_parts` |
| B | 2 | `refresh::tests::health_table::health_two_parts_failing_alike` |
| C | 3 | `refresh::tests::health_table::health_three_failing_parts` |
| D | 32 | `refresh::tests::meanings::a_typed_value_belongs_to_the_sketch_hole_as_it_was` |
| E | 35 | `refresh::tests::orders::the_status_counts_the_waiting_rows_in_every_order` |
| F | 39 | `refresh::tests::health_table::a_notice_is_said_in_the_take_the_tree_shows_it_while_a_long_build_is_pending_chamfer` |

## One process per six tests

| Run | User s | System s | CPU s | Real s | Attributed CPU s | Yields | Unchanged | Finished |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| spin1 | 5086.49 | 382.78 | 5469.27 | 1214.47 | 5469.050 | 818492182 | 752570674 | 6 |
| wake1 | 2545.85 | 20.85 | 2566.7 | 1096.81 | 2566.505 | 0 | 13674 | 6 |
| spin2 | 5017.26 | 304.22 | 5321.48 | 1115.46 | 5321.258 | 808549477 | 756046883 | 6 |
| wake2 | 2483.57 | 19.01 | 2502.58 | 1189.3 | 2502.382 | 0 | 13665 | 6 |

| Across both passes | Polling | Notices |
| --- | ---: | ---: |
| User seconds | 10,103.75 | 5,029.42 |
| System seconds | 687.00 | 39.86 |
| CPU seconds | 10,790.75 | 5,069.28 |
| Real seconds | 2,329.93 | 2,286.11 |
| Instrumented yields | 1,627,041,659 | 0 |
| Unchanged rounds | 1,508,617,557 | 27,339 |

## Test and worker CPU

| ID | Run | User s | System s | Real s | CPU s | Test s | Workers s | Yields | Unchanged | Idle + wait CPU s | Exact | Repeat OK | Exact CPU s | Counted cells |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A | spin1 | 1906.078 | 142.711 | 1213.631 | 2048.790 | 1098.860 | 949.930 | 296814319 | 296812873 | 1025.385 | 2130 | 1231 | 942.661 | 49 |
| A | wake1 | 914.392 | 6.517 | 1096.039 | 920.911 | 3.572 | 917.338 | 0 | 2548 | 0.036 | 2089 | 1213 | 911.093 | 49 |
| A | spin2 | 1852.971 | 99.755 | 1115.367 | 1952.728 | 1034.816 | 917.912 | 317713920 | 317712498 | 965.924 | 2160 | 1250 | 911.202 | 49 |
| A | wake2 | 922.910 | 6.779 | 1189.255 | 929.691 | 3.524 | 926.167 | 0 | 2559 | 0.034 | 2061 | 1198 | 920.018 | 49 |
| B | spin1 | 1479.637 | 85.377 | 991.605 | 1565.017 | 787.056 | 777.961 | 136007492 | 136001712 | 743.021 | 26733 | 23578 | 764.834 | 61 |
| B | wake1 | 749.971 | 6.443 | 880.106 | 756.418 | 6.888 | 749.530 | 0 | 6981 | 0.060 | 26874 | 23733 | 737.320 | 61 |
| B | spin2 | 1459.221 | 66.339 | 936.044 | 1525.563 | 752.424 | 773.139 | 135674736 | 135668874 | 710.239 | 27060 | 23901 | 760.303 | 61 |
| B | wake2 | 728.025 | 5.764 | 899.071 | 733.792 | 6.659 | 727.133 | 0 | 6933 | 0.057 | 26607 | 23473 | 715.645 | 61 |
| C | spin1 | 1235.510 | 125.814 | 839.432 | 1361.327 | 752.136 | 609.191 | 280441644 | 280440782 | 689.007 | 1336 | 776 | 602.615 | 49 |
| C | wake1 | 605.852 | 4.483 | 771.135 | 610.337 | 3.572 | 606.764 | 0 | 1782 | 0.024 | 1315 | 767 | 600.992 | 49 |
| C | spin2 | 1224.284 | 105.926 | 802.475 | 1330.212 | 718.720 | 611.492 | 266155233 | 266154374 | 659.252 | 1346 | 782 | 604.781 | 49 |
| C | wake2 | 577.263 | 3.757 | 766.995 | 581.022 | 3.387 | 577.635 | 0 | 1777 | 0.023 | 1327 | 773 | 572.242 | 49 |
| D | spin1 | 194.655 | 9.925 | 102.443 | 204.580 | 96.438 | 108.143 | 21447261 | 18292405 | 90.766 | 4863 | 4090 | 106.478 | 33 |
| D | wake1 | 111.914 | 1.188 | 107.757 | 113.102 | 0.694 | 112.408 | 0 | 1128 | 0.017 | 4896 | 4124 | 110.714 | 33 |
| D | spin2 | 209.310 | 10.997 | 123.498 | 220.307 | 102.455 | 117.852 | 19389390 | 17165590 | 97.459 | 4830 | 4061 | 116.015 | 33 |
| D | wake2 | 106.910 | 1.141 | 95.209 | 108.051 | 0.742 | 107.310 | 0 | 1125 | 0.017 | 4929 | 4154 | 105.748 | 33 |
| E | spin1 | 161.178 | 10.247 | 91.524 | 171.425 | 77.312 | 94.113 | 39860320 | 14338009 | 71.610 | 4070 | 3490 | 92.758 | 28 |
| E | wake1 | 95.452 | 1.310 | 101.316 | 96.762 | 1.658 | 95.104 | 0 | 1031 | 0.009 | 4041 | 3490 | 93.625 | 28 |
| E | spin2 | 159.668 | 10.292 | 92.609 | 169.960 | 74.533 | 95.427 | 33914132 | 12687828 | 69.215 | 4065 | 3490 | 94.018 | 28 |
| E | wake2 | 86.613 | 0.742 | 79.609 | 87.356 | 1.538 | 85.819 | 0 | 1067 | 0.008 | 4056 | 3490 | 84.596 | 28 |
| F | spin1 | 109.351 | 8.559 | 59.846 | 117.910 | 53.369 | 64.541 | 43921146 | 6684893 | 50.863 | 2216 | 2070 | 63.655 | 12 |
| F | wake1 | 68.187 | 0.788 | 59.009 | 68.975 | 0.741 | 68.235 | 0 | 204 | 0.004 | 2216 | 2064 | 67.273 | 12 |
| F | spin2 | 111.717 | 10.770 | 55.548 | 122.488 | 53.051 | 69.436 | 35702066 | 6657719 | 50.712 | 2215 | 2080 | 68.459 | 12 |
| F | wake2 | 61.770 | 0.698 | 55.549 | 62.469 | 0.831 | 61.638 | 0 | 204 | 0.005 | 2219 | 2068 | 60.756 | 12 |

## Every changed take

| ID | Run | Takes | Samples | Gate samples | Settled | Indexed take SHA-256 |
| --- | --- | --- | --- | --- | --- | --- |
| A | spin1 | 1684 | 916 | 0 | 309 | `8fcb18231be17f17a261f7cce7c0a127d51fddafb005c481098e808d650633f4` |
| A | wake1 | 1561 | 921 | 0 | 309 | `3a04b165136e101f0fa9ab688086492fb9173355a8ace0deb60bf63e34415ec6` |
| A | spin2 | 1656 | 920 | 0 | 309 | `772892b00c8648f6f2e4ace4e7bcd0d49bd9923ec174732a16a526ed113861e0` |
| A | wake2 | 1561 | 922 | 0 | 309 | `5d077ec46bb6e2da36b38d180ab2db4141b944cfe8cd7ee18d86ce3a241c4c11` |
| B | spin1 | 6107 | 1185 | 0 | 399 | `4be0eefb5ec6ff352d4cef1c8ca1c87fffe40dc7fe29e8d943580bb0e530ba61` |
| B | wake1 | 6271 | 1184 | 0 | 399 | `d51127f39a665da5fa492b53b5915b34bb8d463ef97a8c43adc093ca3dceb120` |
| B | spin2 | 6189 | 1185 | 0 | 399 | `f3e288fdb3e23e18a3a226e0f9f4d9b38eec53b92c9db4068106ab9be5620690` |
| B | wake2 | 6190 | 1178 | 0 | 399 | `000465962eb358fafe8cacb80541394805a9e5274aec880fce4b8e4cd5818024` |
| C | spin1 | 1101 | 792 | 0 | 309 | `8daf1513b49ee3c1da9b16e1ceb9892d789c20b3b69ba97b76b54fdb1ccd9d42` |
| C | wake1 | 1022 | 795 | 0 | 309 | `145f2a9a7306afe22c589cdacf1a151b5a91b1408508b4f2a780bfa3b75bb2a7` |
| C | spin2 | 1101 | 789 | 0 | 309 | `23a1e6c90ae8caf51178f94ffdf3152d8e88d369d174aaadf61d7e7c36cdacfe` |
| C | wake2 | 1022 | 795 | 0 | 309 | `04dd4169923b16eba339091dfa7f5a72e034ee59f9d95be30cc9146e16d1746e` |
| D | spin1 | 1010 | 171 | 0 | 77 | `cb9e3c9b4678176eca62803abf2c7491134433ad6da2ca20a35648a1e3bdc528` |
| D | wake1 | 1020 | 170 | 0 | 77 | `6b73039d6417da83471d3d41f56db5e7c16b0cbf9c2786cf75357443d9120e22` |
| D | spin2 | 959 | 166 | 0 | 77 | `ebe65e625ff1516926948a5d45c89ca1489a5fa3e7614b5affce5acbd4215cc5` |
| D | wake2 | 1015 | 170 | 0 | 77 | `127497aec1a1e82c5ef3860bbe0e53d8ae7ea193fbc81e1bc2076619e190cf39` |
| E | spin1 | 1081 | 143 | 276 | 84 | `9a981a50f874d79db86db3f773a450d4b7c0b4c594c0d3e630f95cb2b0a714d1` |
| E | wake1 | 1076 | 140 | 257 | 84 | `861d9a72c1efd242d6f9137369098655e08cc0e6b755406a277274a3548655b3` |
| E | spin2 | 1050 | 142 | 285 | 84 | `9c80cf5fa32165e2d4661cf5e4e64b4830a54bffc780b90878cf15ab5fb3be54` |
| E | wake2 | 1104 | 141 | 284 | 84 | `0761bb4068284e02fe27ab9edb496bc4340a9698cc903cc41c0ffaa568d608e3` |
| F | spin1 | 420 | 48 | 0 | 36 | `1afc5f5c613dfd5057dd111d0b7b7d4af9d39705bba80c6e4bc3be8d8a484b59` |
| F | wake1 | 420 | 48 | 0 | 36 | `1afc5f5c613dfd5057dd111d0b7b7d4af9d39705bba80c6e4bc3be8d8a484b59` |
| F | spin2 | 419 | 48 | 0 | 36 | `3a1d38d81f86d205b2fb9211e70af15d572c4274340f47e3d07ed8b500220058` |
| F | wake2 | 420 | 48 | 0 | 36 | `1afc5f5c613dfd5057dd111d0b7b7d4af9d39705bba80c6e4bc3be8d8a484b59` |

## Comparisons and first differences

Numbers are one-based positions of the first mismatch. “Same” in a sample column includes pairs of empty streams. Only E uses the ordered sample helper.

| ID | Pair | Indexed take | Full trace | Visible samples | Gate samples | Settled |
| --- | --- | --- | --- | --- | --- | --- |
| A | spin1 vs wake1 | 17 | 26 | 36 | same | same |
| A | spin2 vs wake2 | 19 | 29 | 18 | same | same |
| A | spin1 vs spin2 | 17 | 26 | 36 | same | same |
| A | wake1 vs wake2 | 34 | 56 | 18 | same | same |
| B | spin1 vs wake1 | 73 | 91 | 53 | same | same |
| B | spin2 vs wake2 | 34 | 41 | 6 | same | same |
| B | spin1 vs spin2 | 34 | 41 | 6 | same | same |
| B | wake1 vs wake2 | 43 | 51 | 53 | same | same |
| C | spin1 vs wake1 | 9 | 14 | 267 | same | same |
| C | spin2 vs wake2 | 23 | 44 | 104 | same | same |
| C | spin1 vs spin2 | 9 | 14 | 104 | same | same |
| C | wake1 vs wake2 | 150 | 318 | 125 | same | same |
| D | spin1 vs wake1 | 8 | 9 | 32 | same | same |
| D | spin2 vs wake2 | 19 | 25 | 32 | same | same |
| D | spin1 vs spin2 | 8 | 9 | 24 | same | same |
| D | wake1 vs wake2 | 53 | 66 | 24 | same | same |
| E | spin1 vs wake1 | 65 | 85 | 60 | 16 | same |
| E | spin2 vs wake2 | 65 | 85 | 60 | 37 | same |
| E | spin1 vs spin2 | 92 | 119 | 60 | 16 | same |
| E | wake1 vs wake2 | 150 | 197 | 60 | 24 | same |
| F | spin1 vs wake1 | same | same | same | same | same |
| F | spin2 vs wake2 | 183 | 219 | same | same | same |
| F | spin1 vs spin2 | 183 | 219 | same | same | same |
| F | wake1 vs wake2 | same | same | same | same | same |

## Transient observations between settled rounds

Each interval ends at the next ordinary round's settled observation, with a trailing interval for later takes. This secondary check compares the set of literal status and tree pairs on changed takes within the same interval. It detects missing states even when the same state appeared earlier elsewhere. It ignores order and multiplicity here only. The primary hashes above keep both.

| ID | Left vs right | Intervals differing | Left only | Right only | First interval |
| --- | --- | --- | --- | --- | --- |
| A | spin1 vs wake1 | 49 | 141 | 128 | 7 |
| A | spin2 vs wake2 | 44 | 161 | 149 | 3 |
| A | spin1 vs spin2 | 59 | 181 | 181 | 3 |
| A | wake1 vs wake2 | 22 | 104 | 105 | 6 |
| B | spin1 vs wake1 | 28 | 39 | 38 | 16 |
| B | spin2 vs wake2 | 39 | 55 | 48 | 3 |
| B | spin1 vs spin2 | 34 | 49 | 49 | 3 |
| B | wake1 vs wake2 | 31 | 46 | 40 | 16 |
| C | spin1 vs wake1 | 31 | 44 | 28 | 7 |
| C | spin2 vs wake2 | 41 | 61 | 45 | 7 |
| C | spin1 vs spin2 | 50 | 61 | 61 | 22 |
| C | wake1 vs wake2 | 7 | 20 | 20 | 45 |
| D | spin1 vs wake1 | 3 | 11 | 10 | 14 |
| D | spin2 vs wake2 | 4 | 14 | 16 | 13 |
| D | spin1 vs spin2 | 3 | 17 | 14 | 13 |
| D | wake1 vs wake2 | 4 | 15 | 15 | 13 |
| E | spin1 vs wake1 | 10 | 71 | 94 | 18 |
| E | spin2 vs wake2 | 7 | 33 | 50 | 24 |
| E | spin1 vs spin2 | 11 | 65 | 46 | 18 |
| E | wake1 vs wake2 | 8 | 80 | 55 | 21 |
| F | spin1 vs wake1 | 0 | 0 | 0 | — |
| F | spin2 vs wake2 | 0 | 0 | 0 | — |
| F | spin1 vs spin2 | 0 | 0 | 0 | — |
| F | wake1 vs wake2 | 0 | 0 | 0 | — |

The next counts require the state to appear in **both** passes on one side and in **neither** pass on the other side in the same interval. This is a diagnostic on two repetitions. It cannot prove that waiting caused a particular difference.

| ID | Only with polling | Only with notices |
| --- | --- | --- |
| A | 10 | 17 |
| B | 4 | 2 |
| C | 7 | 2 |
| D | 1 | 4 |
| E | 5 | 9 |
| F | 0 | 0 |

## What ran

On 2026-12-12, branch `testtime1` merged `main` at `5e1cadc7` into `da131444`. The spin binary came from `176c821b` with the trace counters, the wake binary from `b3bed562370a9fe09c9caaff42a9a1d85efafb62` with the wait change. Both were release test binaries built offline for `solid` with `--features testtime`, `RUSTC_BOOTSTRAP=solid` and private `SOLID_TESTTIME` directories. The feature defaults off. The binaries live in `spin/` and `wake/`. See `run6.sh` and `six` for the exact invocation. Each pass ran all six exact names together under the project's runner, in one foreground process with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. The order was spin, wake, wake, spin. Builds are excluded. These are ranks among the 70 status tests in stage 1. The middle choices cover drafting, ordered answers and a withheld long build.

The process totals are from `/usr/bin/time -p`. For each test, the Rust spawn hook attributes the libtest thread and all its descendants recursively, sampling Mach thread user and system CPU at thread exit. Real seconds per test run from the spawn hook to test-thread exit. They overlap. The stage 1 per-thread CPU clock measures the sum and the exclusive phases independently. Rounding and work outside these samples can leave small differences. Exact means calls through the same engine boundary as stage 1. Repeat OK requires a successful matching document, rollback, body ID, prepared recipe and answer, completed earlier in the process. Request counts can vary with scheduling. No cache or starting-state reuse was added.

Yields count the instrumented yield sites. Unchanged counts nonterminal ordinary rounds with no increment of `combine::TAKES`. Gate and file waits have their own CPU accounting. Idle plus wait combines unchanged poll CPU with the separate wait phases. Cells are the existing health grid counts A–C and meanings panel count D. E and F use the logged fixture completions, one for each generated order, including both sets of orders in E. Fixture attempts without an applicable edit are excluded by the original health table.

## What the hashes cover

For every changed take, both reply paths record the existing thread-local take counter after publishing notices and refreshing the selected hole count, followed by the literal status and ordered tree captions. The diagnostic tree read is excluded from the harness's existing mark-walk count. The check in `health_table/notices.rs` and both its inputs are untouched. The primary SHA-256 input is the UTF-8 sequence of decimal index, tab, Rust Debug status, tab, Rust Debug caption vector and LF. Indices are checked for consecutiveness from one. No sorting, collapsing, status rewriting or dropping duplicate changed takes. A match requires the same bytes in the same order.

The first-difference columns give one-based positions. Full trace includes the take, ordinary sample, ordered sample and settled records with their indices. Ordinary samples are the first and each distinct status/tree pair in `round`. Gate samples come from `orders::sample`. Settled means the last pair of each ordinary round. These three supplemental columns compare their own sequences of literal status/tree pairs without global indices to distinguish an index shift from a visible difference. A column with zero samples on both sides also reads “same”. Agreement at settlement alone does not establish equivalence. See `first-differences.txt` for the first differing entry and neighbors, `transients.txt` for interval comparisons and `repeatable-differences.txt` for states specific to both passes of one method. The raw records are in each run's TSV. Reproduce the tables with `python3 compare2.py` in this folder.

## Wait audit

There is one stage 1 unchanged-round counter, inside `refresh::tests::round`. Eight yield sites changed, including that counter's loop. None uses a fixed number of idle polls as evidence of absence.

| Site | Condition and retained observations |
| --- | --- |
| `refresh::tests::round` | Take immediately, run notice checks, sample first and changed status/tree, then check quiet. Recheck immediately on a changed take. Otherwise wait for a worker notice. The final drain still uses this loop. |
| `orders::wait_for_all` | Fill the gate and check every expected final answer of the requested kind. A wake permits another check. No gate release by the wait. |
| `orders::display_then_histories` | The display loop still takes real batches through any resubmission. Wait for the current history request and final preview in the gate. |
| `orders::take_in_order`, InTurn | Keep the rotating priority, single-answer budget, quiet check and no-kind take. Wait only after an unchanged no-kind take. Whole, Cut and HistoriesFirst still release the specified groups, one per history where requested, and drain queued nested answers. |
| `health_table::take_with_long_build` | Preserve the withheld IDs, current histories, round-robin choices, release budgets, receipt check and each transient notice check. Wait on an unchanged no-kind take. Clear holds and drain as before. |
| `health_table::the_cost_of_one_edit_of_a_thirty_row_part` | Count actual window operations. On an unchanged take wait only if still pending. |
| `meanings::take_failed_history` | Take immediately until the request exists. Wait if unchanged and still missing. Receive the actual held answer through the original timed channel. The six-step reset bound is on Undo commands. |
| `tests::wait_for_file` | Try finishing first, wait only while the file is still pending. Recheck on every wake. |

The held New question, hidden part, count and receipt checks still inspect their original samples. In the notices oracle the fixed loops construct unions, with no idle polling. Outside these paths the separately timed circular-axis `drain` still yields on a pending pattern. The independent drafts and visit loops are unchanged. No assertion or deadline was shortened. A wait receives a unit message with the remaining time to the caller's original `GATE_WAIT` deadline. The retained mailbox belongs to one test thread. An early message stays queued, and a stale message can only trigger another poll. The existing UI signal is still sent. Only the test harness blocks. Production selects the original signal function at the callback sites. No worker protocol, calculation, deferred action, or application event loop changed.

## Missed notice

The default release probe `refresh::tests::the_designers_bracket_chamfer_too_large_names_only_the_chamfer` passed on the branch. A private archive of `b3bed562` in `missed/`, with its own target, replaced only the display worker's test wake callback with the original UI signal. This suppresses the harness's display wake source, leaving the answers in place. The same test failed at 900.26 s with “timed out waiting for display, nested build or history answer in round”, the last status “Ready” and the tree. Cargo returned 101. The project gate is 900 seconds. See `wakeprobe.txt` and `missed.txt`. The private build time is excluded from that test duration.

## Scope and verification

The original 1,132 names remain. Merging main added 22 in `sketch_tools` and `sketch_ui`. The 1,154-name baseline, default result and instrumented result are byte-identical (`merged-list.txt`, `s2-list.txt`, `s2-list-timed.txt`, SHA-256 `e9c3383371fcf660d7213abd55c80152c83a2c301a8dd3372fe4502127745dab`). Cell counts per pass are 49, 61, 49, 33, 28 and 12 for A through F. The tests' generation, assertions, oracle, initial poll, gate rules and final drain are unchanged in the diff. The measured intermediate sequences do differ.

The new wait and mailbox live under the app's test module. In shared files the display, command, history completion, replacement and file callbacks select a test wrapper under `cfg(test)`. Only the test path additionally signals after each history send, since a batch can deliver parts before its completion callback. Under `cfg(not(test))` the callback is the existing UI signal. The shared expressions pass or call that selected function. No production worker needs a new API. The separate engine trace extension is behind the default-off `testtime` feature, since the engine is a dependency compiled without the app's test configuration. No wait code was added there. The default offline release app built, with the existing unused `row_notes` warning. Both symbol and string checks found zero harness markers. The binary was never launched.

The default build passed 15 narrow tests (clock, seam, temporary-place guards, bracket and thirty-row edit) and 40 working-files tests. See `s2guards.txt`, `s2files.txt`, `s2release.txt`. The full three-module trace and whole crate await the release check. No demo, volume run, status or notices fault switches, single-thread run or full model/engine suite in this stage. No caching or copied starting state.
