# Table 3 · Status tests after v0.34.3

**All 70 tests passed each way. All 6,968 settled observations match, test by test.** The notice run used 13,200.24 CPU seconds, down 19,786.57 (59.98%). Real time fell 21.32% in this pair on the shared machine. The earlier six-test sample had a much smaller real-time change. Only the three status modules are included.

[Repeated observations](states3.md) covers the 36 narrow executions before the whole runs. The control was a private copy of the merged branch with the wait commit reversed, including the same take and exact-call counters. Both sides ran one release test process through the project runner. Four Cargo jobs and four test threads were set throughout. Offline builds were warmed and excluded from timing. These are measurements of the original work with no caching or copied fixtures.

## Process totals

| Method | User s | System s | CPU s | Real s | Attributed CPU s | Unchanged + wait CPU s | Yields | Unchanged rounds |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Poll | 29,184.09 | 3,802.72 | 32,986.81 | 6,519.08 | 32,961.115 | 18,083.333 | 5,668,308,960 | 2,396,293,636 |
| Notice | 13,074.79 | 125.45 | 13,200.24 | 5,129.17 | 13,176.607 | 1.065 | 0 | 63,441 |

## Settled comparisons

| Method | Tests | Settled pairs | SHA-256 |
| --- | --- | --- | --- |
| Poll | 70 | 6968 | `8d8986d91b28f9667e80cf54da5f430beaa4ca8d8f9182b9f9d50ff748ab5d40` |
| Notice | 70 | 6968 | `8d8986d91b28f9667e80cf54da5f430beaa4ca8d8f9182b9f9d50ff748ab5d40` |

| Module | Tests | Pairs | Shared SHA-256 |
| --- | --- | --- | --- |
| health_table | 40 | 5836 | `54b2341776abba1f25c022b4374cd6c58006f4f1111a7d7ba7fbddef0faa2afe` |
| orders | 16 | 696 | `9ad3bc0192bc53d51a14037d10ce478fd72cb3813392f9bae05d537b33eb1ed2` |
| meanings | 14 | 436 | `f52b6d49fbf0ce700c25d4fd81770a1d90c6526de40efd78de9e13f13163637c` |

The digest input is full test name in sorted order, NUL, the chronological settled records, then NUL, repeated for each test. Each record is the literal Rust Debug status, tab, ordered Debug caption vector and LF in UTF-8. No take index or intermediate samples enter it. The raw inputs are `post/pall-settled.bin` and `post/nall-settled.bin`. Two meanings inventory checks have no settled rounds. They remain in the digest by name.

## Repeated successful exact calls with notices

| Module | Exact calls | Repeat OK | Repeat CPU s | Path real s | Held | Open | No matching publication |
| --- | --- | --- | --- | --- | --- | --- | --- |
| health_table | 296,864 | 279,576 | 9,315.665 | 13,018.022 | 71,232 | 206,437 | 1,907 |
| orders | 49,353 | 44,334 | 1,691.771 | 1,841.445 | 14,370 | 28,373 | 1,591 |
| meanings | 28,552 | 22,674 | 184.314 | 134.877 | 533 | 22,076 | 65 |
| Total | 374,769 | 346,584 | 11,191.750 | 14,994.343 | 86,135 | 256,886 | 3,563 |

Held counts actual gate holds at publication and the explicitly withheld histories in meanings. Open includes fixture setup and final drains. A held answer can still be sensitive to arrival order. InTurn chooses among currently available kinds. Only a gate waiting for a complete batch fixes its membership independently of arrival time. A count of held answers is insufficient to license caching.

| Module | Result | At publication | Repeats | CPU s | On path | Path real s | Direct wait real s |
| --- | --- | --- | --- | --- | --- | --- | --- |
| health_table | ok | held | 71,232 | 1,086.805 | 61,494 | 2,521.003 | 2,554.260 |
| health_table | ok | open | 206,437 | 8,213.333 | 140,892 | 10,497.019 | 10,532.609 |
| health_table | ok | unpublished | 1,907 | 15.527 | 0 | 0.000 | 0.000 |
| health_table | ok | total | 279,576 | 9,315.665 | 202,386 | 13,018.022 | 13,086.869 |
| health_table | error | held | 510 | 2.793 | 293 | 4.935 | 7.726 |
| health_table | error | open | 5,734 | 31.073 | 3,611 | 32.906 | 37.792 |
| health_table | error | unpublished | 316 | 0.832 | 0 | 0.000 | 0.000 |
| health_table | error | total | 6,560 | 34.699 | 3,904 | 37.840 | 45.518 |
| orders | ok | held | 14,370 | 203.310 | 10,237 | 195.251 | 189.985 |
| orders | ok | open | 28,373 | 1,483.545 | 8,681 | 1,646.194 | 1,647.450 |
| orders | ok | unpublished | 1,591 | 4.916 | 0 | 0.000 | 0.000 |
| orders | ok | total | 44,334 | 1,691.771 | 18,918 | 1,841.445 | 1,837.436 |
| orders | error | held | 1,146 | 8.551 | 611 | 11.797 | 17.351 |
| orders | error | open | 74 | 0.229 | 58 | 0.623 | 0.622 |
| orders | error | unpublished | 67 | 0.252 | 0 | 0.000 | 0.000 |
| orders | error | total | 1,287 | 9.032 | 669 | 12.420 | 17.973 |
| meanings | ok | manual | 533 | 4.616 | 533 | 4.615 | 4.615 |
| meanings | ok | open | 22,076 | 179.683 | 13,356 | 130.261 | 131.600 |
| meanings | ok | unpublished | 65 | 0.015 | 0 | 0.000 | 0.000 |
| meanings | ok | total | 22,674 | 184.314 | 13,889 | 134.877 | 136.215 |
| meanings | error | manual | 6 | 0.018 | 6 | 0.019 | 0.019 |
| meanings | error | open | 90 | 0.546 | 43 | 0.400 | 0.420 |
| meanings | error | unpublished | 5 | 0.029 | 0 | 0.000 | 0.000 |
| meanings | error | total | 101 | 0.594 | 49 | 0.419 | 0.438 |
| Total | ok | held | 85,602 | 1,290.115 | 71,731 | 2,716.254 | 2,744.245 |
| Total | ok | manual | 533 | 4.616 | 533 | 4.615 | 4.615 |
| Total | ok | open | 256,886 | 9,876.561 | 162,929 | 12,273.474 | 12,311.659 |
| Total | ok | unpublished | 3,563 | 20.458 | 0 | 0.000 | 0.000 |
| Total | ok | total | 346,584 | 11,191.750 | 235,193 | 14,994.343 | 15,060.520 |
| Total | error | held | 1,656 | 11.345 | 904 | 16.732 | 25.077 |
| Total | error | manual | 6 | 0.018 | 6 | 0.019 | 0.019 |
| Total | error | open | 5,898 | 31.848 | 3,712 | 33.929 | 38.834 |
| Total | error | unpublished | 388 | 1.113 | 0 | 0.000 | 0.000 |
| Total | error | total | 7,948 | 44.324 | 4,622 | 50.679 | 63.929 |

The main table follows stage 1 and counts matching successful bodies. The error rows above separate repeats of the same diagnosed failure. Unpublished means no matching notification was recorded for that coordinator, submission and body. This can happen for superseded work. The next table also prices each call at exact completion, before the enclosing reply, including those without a publication.

| Module | At exact end | Repeat OK | CPU s | Path real s | Of which unmatched |
| --- | --- | --- | --- | --- | --- |
| health_table | held | 70,572 | 1,102.932 | 2,526.683 | 480 |
| health_table | open | 209,004 | 8,212.733 | 10,491.339 | 1,427 |
| orders | held | 15,768 | 208.182 | 195.250 | 1,492 |
| orders | open | 28,566 | 1,483.589 | 1,646.195 | 99 |
| meanings | held | 533 | 4.616 | 4.615 | 0 |
| meanings | open | 22,141 | 179.699 | 130.261 | 65 |
| Total | held | 86,873 | 1,315.730 | 2,726.548 | 1,972 |
| Total | open | 259,711 | 9,876.020 | 12,267.795 | 1,591 |

### Accounting

- A call enters the guarded exact build around `Exact::build`. The stage 1 key is document JSON SHA-256, rollback ID, target body ID and the prepared recipe digest including flags, allowance and imported source content. The output digest covers the measured body geometry, topology names, bounds and mass properties, or the error for a failure. An earlier identical result must have finished before this request began, within this process. Concurrent first requests do not count as prior hits. No comparison relies on a document title. The notice run had 4,052 calls without document context, excluded from repeats. No conflicting keyed result was recorded. This comparison does not prove a proposed cache key safe.
- Exact CPU is the engine's coordinator plus kernel work clock. Thread attribution uses the test and descendants by spawn ancestry. The test thread's elapsed seconds include waits. Real seconds summed across tests overlap each other and exceed process real time. CPU phases, exact CPU and loop CPU are overlapping views.
- Path real seconds are an observed dependency estimate. Each blocking receive records entry, return and the publication stamp, coordinator thread and submission carried by its notice. Starting at test exit, walk backwards through the last receive that actually blocked on a tagged job. Follow its notifying coordinator back to submission, counting time in repeated exact calls in that serial job up to the notification. Continue on the test thread before submission. Queued notices and overlapping branches get no additional credit. The direct receive of an intentionally held history is joined to the nearest corresponding history publication. Intervals are checked for overlap per test. This measures the observed path through instrumented waits. It excludes untracked dependencies, including joins and untagged worker handoffs. It is not a forecast of seconds saved if another worker becomes limiting.
- Direct wait real seconds separately intersect each repeated exact call with the actual blocked interval that its own job ended. This can include a wait overlapped by another longer job, unlike the backwards path. Neither measure adds up parallel calls to claim a process speedup.
- Gate masks and withheld IDs are timestamped at changes. A publication is sampled in the callback after enqueue. A hold that changes between enqueue and callback could be classified on the other side. History parts signal separately. Directly withheld meanings histories are marked manual. An answer arriving with its kind released is open even in a gated test. For each repeat see `post/nall-repeats.tsv`, including the earlier event, test, source, body, result, gate, CPU, path, direct wait and timestamps. Event IDs refer to the single notice TSV.

## Test and worker cost

Each row below uses the same thread attribution. Real seconds are summed test durations for module rows. The process totals above are from `/usr/bin/time -p`.

| Name | Method | CPU s | User s | Sys s | Real s | Test CPU s | Worker CPU s | Exact CPU s | Calls | Repeat OK | Yields | Unchanged |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| health_table | Poll | 27,361.526 | 24,249.178 | 3,112.300 | 21,120.528 | 15,744.674 | 11,616.852 | 10,625.232 | 297,175 | 279,973 | 4,855,456,380 | 1,971,117,277 |
| health_table | Notice | 10,966.889 | 10,870.915 | 95.932 | 17,233.704 | 85.116 | 10,881.773 | 9,914.208 | 296,864 | 279,576 | 0 | 48,952 |
| orders | Poll | 4,775.994 | 4,196.486 | 579.497 | 3,734.199 | 2,778.812 | 1,997.182 | 1,976.111 | 49,093 | 44,038 | 741,916,297 | 359,059,589 |
| orders | Notice | 1,913.563 | 1,897.173 | 16.380 | 2,310.572 | 21.483 | 1,892.081 | 1,872.921 | 49,353 | 44,334 | 0 | 7,829 |
| meanings | Poll | 823.595 | 722.975 | 100.617 | 724.728 | 502.786 | 320.809 | 309.298 | 28,596 | 22,752 | 70,936,283 | 66,116,770 |
| meanings | Notice | 296.155 | 292.136 | 4.017 | 376.708 | 6.689 | 289.467 | 279.746 | 28,552 | 22,674 | 0 | 6,660 |
| Total | Poll | 32,961.115 | 29,168.639 | 3,792.415 | 25,579.455 | 19,026.272 | 13,934.842 | 12,910.640 | 374,864 | 346,763 | 5,668,308,960 | 2,396,293,636 |
| Total | Notice | 13,176.607 | 13,060.224 | 116.328 | 19,920.983 | 113.287 | 13,063.321 | 12,066.874 | 374,769 | 346,584 | 0 | 63,441 |

## Twenty highest CPU totals with notices

| Rank | Test | CPU s | Repeat OK | Repeat CPU s | Path real s |
| --- | --- | --- | --- | --- | --- |
| 1 | health_table::health_five_failing_parts | 906.308 | 1,193 | 874.151 | 1,035.907 |
| 2 | health_table::health_two_parts_failing_alike | 741.132 | 23,782 | 600.276 | 662.854 |
| 3 | health_table::an_unheld_end_is_health_on_a_sketch_in_every_order | 638.322 | 5,083 | 602.241 | 637.611 |
| 4 | health_table::a_notice_is_said_in_the_take_the_tree_shows_it_while_a_long_build_is_pending_mirrors | 629.575 | 19,159 | 468.636 | 953.039 |
| 5 | health_table::finding_b_a_suppress_before_the_last_edit_s_counts | 591.188 | 13,930 | 509.972 | 749.781 |
| 6 | health_table::a_full_count_is_the_tree_s_and_its_own_receipt_s_in_every_order | 575.167 | 15,582 | 456.836 | 860.104 |
| 7 | health_table::health_three_failing_parts | 573.203 | 772 | 548.795 | 687.131 |
| 8 | health_table::finding_d_a_sketch_s_cue | 537.276 | 15,026 | 439.846 | 892.565 |
| 9 | health_table::finding_b_a_failing_size_before_the_last_edit_s_counts | 523.372 | 15,421 | 454.120 | 746.221 |
| 10 | health_table::finding_d_new_s_question | 510.788 | 18,133 | 419.161 | 670.488 |
| 11 | health_table::finding_b_a_rename_before_the_last_edit_s_counts | 508.862 | 14,628 | 420.099 | 743.766 |
| 12 | health_table::finding_c_a_selection_after_the_counts | 505.458 | 14,628 | 417.207 | 762.359 |
| 13 | health_table::finding_c_a_cancel_after_the_counts | 504.455 | 14,628 | 416.524 | 704.286 |
| 14 | health_table::finding_d_delete_s_question | 502.629 | 14,628 | 415.657 | 744.680 |
| 15 | orders::a_rolled_back_union_whose_tool_fails_shows_its_stock_in_every_order | 319.336 | 569 | 285.130 | 262.111 |
| 16 | health_table::finding_a_an_edit_at_once_after_opening | 308.104 | 5,221 | 244.347 | 349.813 |
| 17 | health_table::health_a_failing_row_in_the_middle | 302.018 | 19,403 | 281.800 | 211.327 |
| 18 | health_table::health_rolled_back_above_the_failure | 277.535 | 14,130 | 263.958 | 189.512 |
| 19 | orders::two_parts_that_fail_in_one_edit_are_both_named_in_every_order | 268.737 | 10,559 | 242.190 | 295.283 |
| 20 | health_table::health_a_failing_part_beside_a_part_that_only_waits | 246.638 | 8,411 | 234.595 | 358.312 |

## Every test

All names below have the prefix `refresh::tests::`.

| Name | Method | CPU s | User s | Sys s | Real s | Test CPU s | Worker CPU s | Exact CPU s | Calls | Repeat OK | Yields | Unchanged |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| health_table::a_full_count_is_the_tree_s_and_its_own_receipt_s_in_every_order | Poll | 1,494.366 | 1,275.442 | 218.920 | 1,204.022 | 929.268 | 565.098 | 482.313 | 15,895 | 15,616 | 385,115,700 | 88,033,202 |
| health_table::a_full_count_is_the_tree_s_and_its_own_receipt_s_in_every_order | Notice | 575.167 | 569.174 | 5.990 | 1,151.131 | 6.033 | 569.134 | 486.307 | 15,895 | 15,582 | 0 | 1,320 |
| health_table::a_notice_is_said_in_the_take_the_tree_shows_it_while_a_long_build_is_pending_chamfer | Poll | 165.828 | 140.763 | 25.065 | 109.510 | 94.323 | 71.506 | 70.502 | 2,194 | 2,048 | 50,028,095 | 9,813,927 |
| health_table::a_notice_is_said_in_the_take_the_tree_shows_it_while_a_long_build_is_pending_chamfer | Notice | 72.198 | 71.496 | 0.701 | 112.618 | 0.858 | 71.339 | 70.331 | 2,217 | 2,062 | 0 | 203 |
| health_table::a_notice_is_said_in_the_take_the_tree_shows_it_while_a_long_build_is_pending_mirrors | Poll | 1,703.015 | 1,453.455 | 249.560 | 1,429.438 | 1,080.277 | 622.738 | 496.866 | 19,606 | 19,061 | 438,780,355 | 68,174,869 |
| health_table::a_notice_is_said_in_the_take_the_tree_shows_it_while_a_long_build_is_pending_mirrors | Notice | 629.575 | 623.265 | 6.310 | 1,322.345 | 1.391 | 628.184 | 501.555 | 19,621 | 19,159 | 0 | 648 |
| health_table::a_notice_is_said_in_the_take_the_tree_shows_it_while_a_long_build_is_pending_point | Poll | 50.522 | 37.176 | 13.345 | 44.844 | 37.399 | 13.123 | 12.343 | 252 | 226 | 27,836,990 | 5,409,740 |
| health_table::a_notice_is_said_in_the_take_the_tree_shows_it_while_a_long_build_is_pending_point | Notice | 14.019 | 13.699 | 0.320 | 43.198 | 0.757 | 13.262 | 12.573 | 252 | 226 | 0 | 72 |
| health_table::an_unheld_end_is_health_on_a_chamfer_in_every_order | Poll | 46.498 | 37.668 | 8.829 | 39.170 | 31.492 | 15.006 | 14.772 | 242 | 195 | 23,526,232 | 6,994,377 |
| health_table::an_unheld_end_is_health_on_a_chamfer_in_every_order | Notice | 16.373 | 16.151 | 0.221 | 37.970 | 1.902 | 14.471 | 14.248 | 242 | 195 | 0 | 198 |
| health_table::an_unheld_end_is_health_on_a_fillet_in_every_order | Poll | 31.631 | 24.244 | 7.386 | 30.342 | 26.451 | 5.179 | 5.033 | 308 | 294 | 20,095,205 | 5,099,372 |
| health_table::an_unheld_end_is_health_on_a_fillet_in_every_order | Notice | 7.864 | 7.674 | 0.188 | 28.740 | 2.771 | 5.093 | 4.942 | 308 | 294 | 0 | 264 |
| health_table::an_unheld_end_is_health_on_a_sketch_in_every_order | Poll | 1,257.987 | 1,167.178 | 90.807 | 785.575 | 632.021 | 625.966 | 622.336 | 5,313 | 5,083 | 123,500,091 | 64,927,933 |
| health_table::an_unheld_end_is_health_on_a_sketch_in_every_order | Notice | 638.322 | 634.164 | 4.157 | 690.668 | 3.014 | 635.309 | 631.567 | 5,313 | 5,083 | 0 | 772 |
| health_table::finding_a_an_edit_at_once_after_opening | Poll | 697.732 | 544.943 | 152.789 | 530.602 | 395.242 | 302.490 | 260.688 | 5,424 | 5,221 | 471,579,848 | 0 |
| health_table::finding_a_an_edit_at_once_after_opening | Notice | 308.104 | 305.726 | 2.377 | 481.143 | 0.947 | 307.157 | 264.783 | 5,424 | 5,221 | 0 | 0 |
| health_table::finding_b_a_failing_size_before_the_last_edit_s_counts | Poll | 1,273.526 | 1,132.564 | 140.962 | 1,046.141 | 746.051 | 527.475 | 468.246 | 15,796 | 15,356 | 167,462,378 | 60,869,955 |
| health_table::finding_b_a_failing_size_before_the_last_edit_s_counts | Notice | 523.372 | 518.588 | 4.784 | 905.415 | 1.477 | 521.896 | 464.192 | 15,863 | 15,421 | 0 | 636 |
| health_table::finding_b_a_rename_before_the_last_edit_s_counts | Poll | 1,290.186 | 1,123.548 | 166.637 | 1,111.367 | 773.498 | 516.687 | 426.981 | 14,628 | 14,628 | 221,873,927 | 57,471,325 |
| health_table::finding_b_a_rename_before_the_last_edit_s_counts | Notice | 508.862 | 503.867 | 4.994 | 951.436 | 1.249 | 507.613 | 420.099 | 14,628 | 14,628 | 0 | 636 |
| health_table::finding_b_a_suppress_before_the_last_edit_s_counts | Poll | 1,309.253 | 1,176.990 | 132.262 | 1,056.654 | 710.869 | 598.384 | 528.825 | 14,112 | 13,930 | 230,576,204 | 53,585,358 |
| health_table::finding_b_a_suppress_before_the_last_edit_s_counts | Notice | 591.188 | 585.527 | 5.661 | 923.743 | 1.183 | 590.005 | 521.923 | 14,112 | 13,930 | 0 | 637 |
| health_table::finding_c_a_cancel_after_the_counts | Poll | 1,155.283 | 1,046.697 | 108.586 | 948.745 | 644.982 | 510.301 | 421.944 | 14,628 | 14,628 | 194,464,214 | 49,909,477 |
| health_table::finding_c_a_cancel_after_the_counts | Notice | 504.455 | 499.418 | 5.036 | 906.046 | 1.149 | 503.305 | 416.524 | 14,628 | 14,628 | 0 | 636 |
| health_table::finding_c_a_selection_after_the_counts | Poll | 1,113.757 | 1,009.816 | 103.941 | 833.998 | 608.491 | 505.266 | 417.956 | 14,628 | 14,628 | 223,921,794 | 45,765,876 |
| health_table::finding_c_a_selection_after_the_counts | Notice | 505.458 | 500.261 | 5.197 | 983.784 | 1.153 | 504.304 | 417.207 | 14,628 | 14,628 | 0 | 636 |
| health_table::finding_d_a_sketch_s_cue | Poll | 1,169.280 | 1,050.422 | 118.857 | 832.333 | 644.726 | 524.553 | 433.911 | 15,240 | 15,026 | 270,074,088 | 47,405,027 |
| health_table::finding_d_a_sketch_s_cue | Notice | 537.276 | 531.873 | 5.403 | 1,152.750 | 1.188 | 536.089 | 443.705 | 15,240 | 15,026 | 0 | 636 |
| health_table::finding_d_delete_s_question | Poll | 1,133.774 | 1,014.000 | 119.774 | 834.374 | 638.262 | 495.512 | 409.829 | 14,628 | 14,628 | 225,124,334 | 48,094,683 |
| health_table::finding_d_delete_s_question | Notice | 502.629 | 497.656 | 4.972 | 953.847 | 1.091 | 501.538 | 415.657 | 14,628 | 14,628 | 0 | 636 |
| health_table::finding_d_new_s_question | Poll | 1,290.770 | 1,152.193 | 138.576 | 995.780 | 769.572 | 521.197 | 431.868 | 18,480 | 18,134 | 243,147,776 | 59,907,538 |
| health_table::finding_d_new_s_question | Notice | 510.788 | 505.594 | 5.194 | 874.614 | 1.191 | 509.597 | 422.783 | 18,480 | 18,133 | 0 | 936 |
| health_table::finding_d_new_while_a_short_count_arrives | Poll | 16.176 | 13.282 | 2.894 | 13.255 | 11.030 | 5.146 | 4.866 | 154 | 143 | 9,890,605 | 2,980,954 |
| health_table::finding_d_new_while_a_short_count_arrives | Notice | 6.099 | 5.956 | 0.142 | 21.575 | 0.739 | 5.361 | 5.081 | 154 | 143 | 0 | 71 |
| health_table::health_a_failing_part_beside_a_part_that_only_waits | Poll | 514.498 | 467.159 | 47.337 | 369.569 | 278.834 | 235.665 | 231.855 | 10,212 | 8,411 | 43,074,381 | 43,071,848 |
| health_table::health_a_failing_part_beside_a_part_that_only_waits | Notice | 246.638 | 244.024 | 2.612 | 449.342 | 4.523 | 242.115 | 238.359 | 10,028 | 8,411 | 0 | 3,992 |
| health_table::health_a_failing_row_and_a_suppressed_row | Poll | 166.925 | 129.932 | 36.990 | 194.859 | 133.848 | 33.077 | 32.079 | 3,507 | 2,546 | 31,565,008 | 31,564,004 |
| health_table::health_a_failing_row_and_a_suppressed_row | Notice | 32.271 | 31.700 | 0.569 | 155.820 | 3.404 | 28.867 | 28.148 | 3,511 | 2,554 | 0 | 2,256 |
| health_table::health_a_failing_row_in_the_middle | Poll | 842.138 | 769.927 | 72.209 | 591.234 | 484.814 | 357.324 | 351.269 | 20,843 | 19,430 | 65,885,610 | 65,882,038 |
| health_table::health_a_failing_row_in_the_middle | Notice | 302.018 | 299.429 | 2.587 | 343.987 | 4.196 | 297.822 | 293.110 | 20,895 | 19,403 | 0 | 4,416 |
| health_table::health_five_failing_parts | Poll | 2,639.507 | 2,349.112 | 290.394 | 2,036.220 | 1,562.189 | 1,077.318 | 1,068.692 | 1,992 | 1,166 | 318,433,261 | 318,431,838 |
| health_table::health_five_failing_parts | Notice | 906.308 | 901.345 | 4.961 | 1,134.458 | 3.366 | 902.942 | 897.086 | 2,048 | 1,193 | 0 | 2,568 |
| health_table::health_one_part_nothing_failing | Poll | 572.976 | 524.892 | 48.082 | 381.216 | 313.014 | 259.962 | 256.436 | 8,522 | 8,039 | 50,021,595 | 50,019,931 |
| health_table::health_one_part_nothing_failing | Notice | 227.576 | 225.662 | 1.912 | 190.617 | 3.658 | 223.919 | 221.135 | 8,477 | 7,993 | 0 | 1,978 |
| health_table::health_rolled_back_above_the_failure | Poll | 726.907 | 674.500 | 52.405 | 448.852 | 391.947 | 334.960 | 330.556 | 14,943 | 14,263 | 54,601,232 | 54,598,265 |
| health_table::health_rolled_back_above_the_failure | Notice | 277.535 | 275.472 | 2.061 | 304.855 | 4.011 | 273.523 | 270.065 | 14,822 | 14,130 | 0 | 3,896 |
| health_table::health_rolled_back_below_the_failure | Poll | 647.194 | 599.520 | 47.672 | 417.412 | 353.790 | 293.404 | 289.326 | 14,554 | 13,604 | 50,424,656 | 50,421,481 |
| health_table::health_rolled_back_below_the_failure | Notice | 239.241 | 237.324 | 1.914 | 292.755 | 4.015 | 235.226 | 232.188 | 14,205 | 13,275 | 0 | 4,029 |
| health_table::health_the_first_row_failing | Poll | 452.566 | 418.563 | 34.001 | 262.044 | 221.359 | 231.207 | 229.030 | 5,539 | 4,168 | 37,067,543 | 37,066,206 |
| health_table::health_the_first_row_failing | Notice | 192.130 | 190.639 | 1.489 | 165.943 | 3.501 | 188.630 | 186.895 | 5,719 | 4,168 | 0 | 2,896 |
| health_table::health_the_last_row_failing | Poll | 520.892 | 436.493 | 84.397 | 413.925 | 292.034 | 228.857 | 221.940 | 630 | 365 | 135,577,740 | 135,577,472 |
| health_table::health_the_last_row_failing | Notice | 188.835 | 187.826 | 1.008 | 262.205 | 3.080 | 185.756 | 181.271 | 630 | 365 | 0 | 962 |
| health_table::health_three_failing_parts | Poll | 1,628.246 | 1,394.055 | 234.190 | 1,369.653 | 974.046 | 654.200 | 646.382 | 1,308 | 764 | 261,278,459 | 261,277,596 |
| health_table::health_three_failing_parts | Notice | 573.203 | 569.801 | 3.401 | 780.548 | 3.300 | 569.903 | 564.589 | 1,324 | 772 | 0 | 1,779 |
| health_table::health_two_parts_failing_alike | Poll | 2,057.275 | 1,861.079 | 196.193 | 1,713.081 | 1,206.471 | 850.805 | 836.068 | 27,002 | 23,883 | 154,324,870 | 154,319,091 |
| health_table::health_two_parts_failing_alike | Notice | 741.132 | 735.204 | 5.925 | 935.027 | 6.724 | 734.408 | 722.781 | 26,888 | 23,782 | 0 | 6,999 |
| health_table::health_twofail_as_saved | Poll | 66.598 | 58.584 | 8.010 | 82.404 | 49.035 | 17.562 | 16.888 | 1,943 | 1,334 | 10,963,545 | 10,963,007 |
| health_table::health_twofail_as_saved | Notice | 16.174 | 15.897 | 0.276 | 59.800 | 3.097 | 13.077 | 12.609 | 1,998 | 1,368 | 0 | 1,062 |
| health_table::health_twofail_built | Poll | 99.680 | 89.177 | 10.500 | 121.474 | 67.075 | 32.605 | 31.702 | 2,113 | 1,602 | 17,861,697 | 17,861,096 |
| health_table::health_twofail_built | Notice | 28.981 | 28.554 | 0.425 | 83.709 | 3.153 | 25.827 | 25.206 | 2,142 | 1,623 | 0 | 1,151 |
| health_table::new_s_question_keeps_the_bar_while_a_failure_arrives_in_every_order | Poll | 244.740 | 215.869 | 28.870 | 167.727 | 133.660 | 111.080 | 109.667 | 4,714 | 4,512 | 57,300,127 | 15,438,015 |
| health_table::new_s_question_keeps_the_bar_while_a_failure_arrives_in_every_order | Notice | 93.516 | 92.782 | 0.733 | 93.751 | 1.240 | 92.276 | 91.167 | 4,744 | 4,533 | 0 | 608 |
| health_table::nothing_of_a_part_is_shown_when_no_row_of_it_built | Poll | 0.548 | 0.452 | 0.096 | 0.431 | 0.419 | 0.129 | 0.128 | 4 | 0 | 138,001 | 138,000 |
| health_table::nothing_of_a_part_is_shown_when_no_row_of_it_built | Notice | 0.140 | 0.137 | 0.002 | 0.350 | 0.049 | 0.091 | 0.090 | 4 | 0 | 0 | 3 |
| health_table::notices::a_repeat_that_adds_nothing_is_said_in_every_order | Poll | 4.838 | 3.447 | 1.390 | 4.959 | 3.985 | 0.853 | 0.802 | 22 | 20 | 6,813,871 | 0 |
| health_table::notices::a_repeat_that_adds_nothing_is_said_in_every_order | Notice | 1.167 | 1.134 | 0.033 | 3.376 | 0.510 | 0.657 | 0.619 | 22 | 20 | 0 | 0 |
| health_table::notices::an_unheld_end_among_the_three_said_leaves_a_union_counted_in_every_order | Poll | 10.327 | 8.393 | 1.933 | 10.802 | 8.193 | 2.134 | 2.080 | 99 | 94 | 5,585,165 | 748,823 |
| health_table::notices::an_unheld_end_among_the_three_said_leaves_a_union_counted_in_every_order | Notice | 2.222 | 2.175 | 0.047 | 7.218 | 0.536 | 1.687 | 1.641 | 99 | 94 | 0 | 142 |
| health_table::notices::an_unheld_end_that_is_the_fourth_notice_is_counted_and_not_said_in_every_order | Poll | 130.241 | 113.606 | 16.635 | 79.518 | 60.270 | 69.971 | 69.351 | 1,375 | 1,330 | 56,837,243 | 6,118,542 |
| health_table::notices::an_unheld_end_that_is_the_fourth_notice_is_counted_and_not_said_in_every_order | Notice | 69.290 | 68.662 | 0.628 | 65.349 | 0.620 | 68.670 | 68.089 | 1,375 | 1,330 | 0 | 165 |
| health_table::notices::combine_warnings_past_three_are_counted_in_every_order | Poll | 9.630 | 7.117 | 2.513 | 9.463 | 7.846 | 1.785 | 1.742 | 99 | 90 | 14,636,975 | 0 |
| health_table::notices::combine_warnings_past_three_are_counted_in_every_order | Notice | 3.017 | 2.933 | 0.084 | 10.515 | 1.132 | 1.884 | 1.838 | 99 | 90 | 0 | 0 |
| health_table::notices::selecting_a_short_row_says_its_count_once_without_its_name | Poll | 1.509 | 1.292 | 0.217 | 1.090 | 1.049 | 0.460 | 0.436 | 14 | 13 | 392,411 | 392,404 |
| health_table::notices::selecting_a_short_row_says_its_count_once_without_its_name | Notice | 0.537 | 0.527 | 0.010 | 1.227 | 0.056 | 0.481 | 0.460 | 14 | 13 | 0 | 11 |
| health_table::the_cost_of_one_edit_of_a_thirty_row_part | Poll | 323.280 | 292.032 | 31.248 | 155.451 | 121.250 | 202.030 | 196.526 | 112 | 0 | 103,777,055 | 6,062,163 |
| health_table::the_cost_of_one_edit_of_a_thirty_row_part | Notice | 203.858 | 201.651 | 2.207 | 155.769 | 0.065 | 203.793 | 199.078 | 112 | 0 | 0 | 29 |
| health_table::the_reviewers_findings_in_every_order | Poll | 498.880 | 431.519 | 67.359 | 440.032 | 303.451 | 195.428 | 192.602 | 6,053 | 5,462 | 51,349,388 | 36,173,146 |
| health_table::the_reviewers_findings_in_every_order | Notice | 169.047 | 167.654 | 1.391 | 193.905 | 2.737 | 166.310 | 164.060 | 6,028 | 5,440 | 0 | 1,045 |
| health_table::twofail_steps_status_by_status | Poll | 2.548 | 2.080 | 0.468 | 2.963 | 2.142 | 0.406 | 0.396 | 47 | 32 | 548,711 | 548,698 |
| health_table::twofail_steps_status_by_status | Notice | 0.304 | 0.296 | 0.007 | 2.154 | 0.049 | 0.254 | 0.247 | 47 | 32 | 0 | 28 |
| meanings::a_typed_value_belongs_to_the_axis_dimension_as_it_was | Poll | 63.644 | 53.335 | 10.309 | 54.823 | 40.384 | 23.261 | 22.315 | 2,603 | 2,210 | 5,736,640 | 5,242,691 |
| meanings::a_typed_value_belongs_to_the_axis_dimension_as_it_was | Notice | 22.889 | 22.572 | 0.317 | 31.120 | 0.384 | 22.505 | 21.659 | 2,603 | 2,209 | 0 | 553 |
| meanings::a_typed_value_belongs_to_the_chamfer_as_it_was | Poll | 31.011 | 25.502 | 5.508 | 24.809 | 18.615 | 12.396 | 12.110 | 785 | 740 | 2,370,109 | 2,271,313 |
| meanings::a_typed_value_belongs_to_the_chamfer_as_it_was | Notice | 11.348 | 11.215 | 0.133 | 11.889 | 0.296 | 11.052 | 10.796 | 785 | 740 | 0 | 193 |
| meanings::a_typed_value_belongs_to_the_cylinder_hole_as_it_was | Poll | 97.304 | 85.917 | 11.386 | 100.152 | 66.303 | 31.002 | 28.485 | 5,698 | 4,259 | 8,800,364 | 8,111,790 |
| meanings::a_typed_value_belongs_to_the_cylinder_hole_as_it_was | Notice | 28.201 | 27.654 | 0.547 | 59.166 | 1.522 | 26.680 | 24.617 | 5,722 | 4,285 | 0 | 1,447 |
| meanings::a_typed_value_belongs_to_the_extrude_as_it_was | Poll | 38.250 | 33.614 | 4.636 | 33.607 | 22.303 | 15.947 | 14.562 | 1,783 | 1,647 | 3,045,219 | 2,845,595 |
| meanings::a_typed_value_belongs_to_the_extrude_as_it_was | Notice | 13.453 | 13.257 | 0.196 | 17.700 | 0.237 | 13.217 | 12.110 | 1,859 | 1,731 | 0 | 326 |
| meanings::a_typed_value_belongs_to_the_extrude_cut_as_it_was | Poll | 39.038 | 36.568 | 2.470 | 40.839 | 20.659 | 18.379 | 17.809 | 1,551 | 1,226 | 3,410,147 | 3,160,769 |
| meanings::a_typed_value_belongs_to_the_extrude_cut_as_it_was | Notice | 15.525 | 15.347 | 0.178 | 19.014 | 0.199 | 15.326 | 14.891 | 1,529 | 1,207 | 0 | 329 |
| meanings::a_typed_value_belongs_to_the_fillet_as_it_was | Poll | 18.165 | 17.054 | 1.111 | 18.331 | 8.897 | 9.269 | 8.962 | 886 | 796 | 1,760,515 | 1,363,587 |
| meanings::a_typed_value_belongs_to_the_fillet_as_it_was | Notice | 8.120 | 8.017 | 0.103 | 10.238 | 0.311 | 7.809 | 7.570 | 900 | 797 | 0 | 195 |
| meanings::a_typed_value_belongs_to_the_mirror_as_it_was | Poll | 55.439 | 49.739 | 5.700 | 49.229 | 31.136 | 24.303 | 23.760 | 1,665 | 1,299 | 4,525,155 | 4,155,721 |
| meanings::a_typed_value_belongs_to_the_mirror_as_it_was | Notice | 20.818 | 20.601 | 0.217 | 23.591 | 0.355 | 20.464 | 20.026 | 1,685 | 1,299 | 0 | 348 |
| meanings::a_typed_value_belongs_to_the_pattern_as_it_was | Poll | 41.324 | 35.056 | 6.268 | 41.727 | 27.383 | 13.942 | 13.091 | 2,489 | 1,783 | 3,758,121 | 3,348,402 |
| meanings::a_typed_value_belongs_to_the_pattern_as_it_was | Notice | 12.275 | 12.045 | 0.230 | 22.608 | 0.823 | 11.451 | 10.749 | 2,485 | 1,737 | 0 | 609 |
| meanings::a_typed_value_belongs_to_the_pattern_in_two_directions_as_it_was | Poll | 54.999 | 45.328 | 9.672 | 56.116 | 38.875 | 16.124 | 14.752 | 3,843 | 2,872 | 4,878,145 | 4,519,721 |
| meanings::a_typed_value_belongs_to_the_pattern_in_two_directions_as_it_was | Notice | 14.517 | 14.169 | 0.348 | 33.246 | 1.227 | 13.290 | 12.085 | 3,869 | 2,919 | 0 | 987 |
| meanings::a_typed_value_belongs_to_the_revolve_as_it_was | Poll | 45.012 | 37.655 | 7.356 | 36.835 | 27.659 | 17.353 | 16.700 | 1,797 | 1,394 | 3,988,127 | 3,570,265 |
| meanings::a_typed_value_belongs_to_the_revolve_as_it_was | Notice | 16.300 | 16.083 | 0.217 | 20.159 | 0.340 | 15.960 | 15.419 | 1,797 | 1,394 | 0 | 422 |
| meanings::a_typed_value_belongs_to_the_sketch_hole_as_it_was | Poll | 296.110 | 263.994 | 32.116 | 235.887 | 176.247 | 119.863 | 117.990 | 4,988 | 4,252 | 24,876,981 | 23,786,938 |
| meanings::a_typed_value_belongs_to_the_sketch_hole_as_it_was | Notice | 115.227 | 113.876 | 1.351 | 113.100 | 0.790 | 114.437 | 112.747 | 4,810 | 4,082 | 0 | 1,131 |
| meanings::a_typed_value_is_kept_through_what_does_not_change_its_meaning | Poll | 43.297 | 39.212 | 4.085 | 32.372 | 24.325 | 18.972 | 18.760 | 508 | 274 | 3,786,760 | 3,739,978 |
| meanings::a_typed_value_is_kept_through_what_does_not_change_its_meaning | Notice | 17.480 | 17.298 | 0.182 | 14.877 | 0.205 | 17.276 | 17.077 | 508 | 274 | 0 | 120 |
| meanings::every_check_box_of_the_properties_panel_is_a_control_of_its_rows | Poll | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 | 0 | 0 | 0 | 0 |
| meanings::every_check_box_of_the_properties_panel_is_a_control_of_its_rows | Notice | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 | 0 | 0 | 0 | 0 |
| meanings::every_panel_of_the_table_is_run | Poll | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 | 0 | 0 | 0 | 0 |
| meanings::every_panel_of_the_table_is_run | Notice | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 | 0 | 0 | 0 | 0 |
| orders::a_box_whose_fillet_and_hole_fail_shows_the_box_in_every_order | Poll | 17.107 | 13.828 | 3.279 | 19.226 | 12.702 | 4.405 | 4.309 | 414 | 305 | 6,876,727 | 2,808,916 |
| orders::a_box_whose_fillet_and_hole_fail_shows_the_box_in_every_order | Notice | 4.817 | 4.707 | 0.110 | 15.822 | 0.633 | 4.184 | 4.088 | 418 | 307 | 0 | 163 |
| orders::a_failing_part_that_is_not_shown_is_named_in_every_order | Poll | 340.230 | 298.826 | 41.403 | 288.906 | 206.464 | 133.766 | 131.469 | 3,508 | 3,105 | 50,748,855 | 25,609,897 |
| orders::a_failing_part_that_is_not_shown_is_named_in_every_order | Notice | 123.779 | 122.706 | 1.072 | 136.967 | 1.328 | 122.452 | 120.335 | 3,508 | 3,106 | 0 | 492 |
| orders::a_first_solid_beside_another_failing_part_in_every_order | Poll | 624.015 | 553.773 | 70.240 | 497.901 | 388.182 | 235.832 | 232.201 | 6,816 | 5,805 | 64,458,043 | 46,264,342 |
| orders::a_first_solid_beside_another_failing_part_in_every_order | Notice | 219.347 | 217.184 | 2.162 | 225.509 | 2.491 | 216.857 | 213.536 | 6,828 | 5,805 | 0 | 1,474 |
| orders::a_first_solid_that_cannot_build_in_every_order | Poll | 96.713 | 83.729 | 12.983 | 73.211 | 58.568 | 38.144 | 37.797 | 966 | 693 | 14,668,215 | 8,310,028 |
| orders::a_first_solid_that_cannot_build_in_every_order | Notice | 37.844 | 37.454 | 0.389 | 33.515 | 1.320 | 36.524 | 36.189 | 963 | 693 | 0 | 239 |
| orders::a_name_with_a_full_stop_is_said_whole_in_every_order | Poll | 395.578 | 344.948 | 50.630 | 314.976 | 249.432 | 146.145 | 143.542 | 4,356 | 3,954 | 57,195,055 | 31,376,842 |
| orders::a_name_with_a_full_stop_is_said_whole_in_every_order | Notice | 133.265 | 132.116 | 1.148 | 154.767 | 1.473 | 131.792 | 129.373 | 4,375 | 3,972 | 0 | 729 |
| orders::a_part_with_two_causes_in_every_order | Poll | 128.169 | 110.772 | 17.396 | 95.527 | 75.190 | 52.979 | 52.383 | 1,947 | 1,857 | 26,904,526 | 8,954,084 |
| orders::a_part_with_two_causes_in_every_order | Notice | 49.268 | 48.808 | 0.459 | 48.529 | 0.752 | 48.516 | 47.967 | 1,947 | 1,857 | 0 | 189 |
| orders::a_receipt_that_holds_the_parts_words_stands_in_every_order | Poll | 93.926 | 82.096 | 11.830 | 69.112 | 55.745 | 38.181 | 37.853 | 823 | 693 | 12,272,853 | 8,259,946 |
| orders::a_receipt_that_holds_the_parts_words_stands_in_every_order | Notice | 36.356 | 35.941 | 0.415 | 32.975 | 0.742 | 35.614 | 35.303 | 813 | 693 | 0 | 205 |
| orders::a_rolled_back_union_whose_tool_fails_shows_its_stock_in_every_order | Poll | 773.410 | 684.668 | 88.742 | 565.088 | 430.042 | 343.368 | 338.368 | 682 | 582 | 75,256,040 | 70,191,717 |
| orders::a_rolled_back_union_whose_tool_fails_shows_its_stock_in_every_order | Notice | 319.336 | 316.892 | 2.444 | 300.725 | 0.790 | 318.546 | 314.092 | 661 | 569 | 0 | 218 |
| orders::rolled_back_above_a_feature_that_fails_names_it_in_every_order | Poll | 115.190 | 99.568 | 15.622 | 86.232 | 70.435 | 44.755 | 44.314 | 1,342 | 1,298 | 20,140,503 | 9,391,866 |
| orders::rolled_back_above_a_feature_that_fails_names_it_in_every_order | Notice | 43.618 | 43.192 | 0.426 | 47.871 | 0.827 | 42.792 | 42.370 | 1,342 | 1,298 | 0 | 218 |
| orders::the_part_not_rolled_back_names_its_failure_once_in_every_order | Poll | 137.387 | 116.895 | 20.491 | 99.377 | 82.701 | 54.685 | 54.108 | 1,837 | 1,760 | 30,071,094 | 10,021,337 |
| orders::the_part_not_rolled_back_names_its_failure_once_in_every_order | Notice | 48.213 | 47.731 | 0.482 | 49.948 | 0.873 | 47.340 | 46.827 | 1,837 | 1,760 | 0 | 189 |
| orders::the_redrawn_link_shows_the_row_that_built_in_every_order | Poll | 171.971 | 133.206 | 38.765 | 114.642 | 78.380 | 93.592 | 92.583 | 1,759 | 1,676 | 114,962,425 | 115,954 |
| orders::the_redrawn_link_shows_the_row_that_built_in_every_order | Notice | 88.055 | 87.341 | 0.714 | 70.211 | 0.809 | 87.247 | 86.294 | 1,821 | 1,744 | 0 | 16 |
| orders::the_status_counts_the_waiting_rows_in_every_order | Poll | 257.906 | 228.621 | 29.284 | 197.113 | 157.110 | 100.796 | 99.228 | 4,001 | 3,537 | 37,497,304 | 25,355,554 |
| orders::the_status_counts_the_waiting_rows_in_every_order | Notice | 100.541 | 99.402 | 1.138 | 136.844 | 2.229 | 98.312 | 96.778 | 3,986 | 3,537 | 0 | 1,066 |
| orders::three_parts_that_fail_in_one_edit_are_all_named_in_every_order | Poll | 532.893 | 474.252 | 58.640 | 452.315 | 310.110 | 222.783 | 220.235 | 4,424 | 3,810 | 64,201,251 | 38,023,212 |
| orders::three_parts_that_fail_in_one_edit_are_all_named_in_every_order | Notice | 219.470 | 217.969 | 1.501 | 337.356 | 1.951 | 217.519 | 215.033 | 4,468 | 3,850 | 0 | 620 |
| orders::two_failures_one_above_and_one_below_the_bar_in_every_order | Poll | 116.253 | 102.956 | 13.297 | 87.388 | 71.304 | 44.949 | 44.493 | 1,342 | 1,298 | 22,298,457 | 11,053,570 |
| orders::two_failures_one_above_and_one_below_the_bar_in_every_order | Notice | 45.462 | 45.037 | 0.424 | 63.968 | 0.889 | 44.573 | 44.123 | 1,342 | 1,298 | 0 | 218 |
| orders::two_parts_that_fail_alike_are_both_said_in_every_order | Poll | 405.273 | 360.230 | 45.041 | 351.442 | 230.152 | 175.120 | 172.709 | 3,653 | 3,229 | 39,302,360 | 28,486,168 |
| orders::two_parts_that_fail_alike_are_both_said_in_every_order | Notice | 175.453 | 174.150 | 1.303 | 289.311 | 1.678 | 173.775 | 171.409 | 3,710 | 3,286 | 0 | 581 |
| orders::two_parts_that_fail_in_one_edit_are_both_named_in_every_order | Poll | 569.973 | 508.118 | 61.854 | 421.741 | 302.295 | 267.679 | 270.519 | 11,223 | 10,436 | 105,062,589 | 34,836,156 |
| orders::two_parts_that_fail_in_one_edit_are_both_named_in_every_order | Notice | 268.737 | 266.544 | 2.192 | 366.253 | 2.699 | 266.039 | 269.203 | 11,334 | 10,559 | 0 | 1,212 |

## Per-test repeats and settled digests

| Test | Repeat CPU s | Path real s | Held | Open | Unmatched | Settlements | Matching SHA-256 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| health_table::a_full_count_is_the_tree_s_and_its_own_receipt_s_in_every_order | 456.836 | 860.104 | 6,024 | 9,558 | 0 | 396 | `b568ee64ff9f3ce793d68cfa9f53f7614683c1e342e512aa0a3926a4aeddcf70` |
| health_table::a_notice_is_said_in_the_take_the_tree_shows_it_while_a_long_build_is_pending_chamfer | 62.608 | 90.275 | 1,027 | 879 | 156 | 36 | `ab02689b8ad8597ed0bcd14e08a2f90afafb7396cc607460750e33a49a273afe` |
| health_table::a_notice_is_said_in_the_take_the_tree_shows_it_while_a_long_build_is_pending_mirrors | 468.636 | 953.039 | 9,664 | 9,466 | 29 | 48 | `4505a8bf109c8d6bcfdd5841ba091d16a90313012000e3c9b77be8ffd94eda76` |
| health_table::a_notice_is_said_in_the_take_the_tree_shows_it_while_a_long_build_is_pending_point | 11.508 | 28.624 | 147 | 79 | 0 | 36 | `553b3ceaee911cb8825f6d303a154446b43b2fa50c42c6907098b955d1bef11b` |
| health_table::an_unheld_end_is_health_on_a_chamfer_in_every_order | 10.956 | 18.223 | 40 | 155 | 0 | 132 | `d9fe653c33519a843f07dfb74e84564ad47f61bd78ea713fc585dc9d7a36f36b` |
| health_table::an_unheld_end_is_health_on_a_fillet_in_every_order | 4.702 | 8.922 | 40 | 254 | 0 | 132 | `8c32a88359f7d5e3c3a806eceec52ce15e593b4a9f6a0177c145f60a15af871d` |
| health_table::an_unheld_end_is_health_on_a_sketch_in_every_order | 602.241 | 637.611 | 1,635 | 3,448 | 0 | 132 | `e0f92533a75af5b6601d23134a8e862cacb3c895b6d9ef8cad60c9e4841159ad` |
| health_table::finding_a_an_edit_at_once_after_opening | 244.347 | 349.813 | 5,221 | 0 | 0 | 12 | `e50abde5aba6aea66c7b43c70d8befa547e997f4dbe7668c38b0dc930e01c9e4` |
| health_table::finding_b_a_failing_size_before_the_last_edit_s_counts | 454.120 | 746.221 | 5,865 | 9,276 | 280 | 36 | `4dadad1cc66633907a1fee43a4f0cae79b1da9bae4f4235f54fa9437a54a93eb` |
| health_table::finding_b_a_rename_before_the_last_edit_s_counts | 420.099 | 743.766 | 5,352 | 9,276 | 0 | 36 | `a3cb1c53351f151f6c71d4d8159f25ad1ccc1d92580bbb0038b02c329e6b6264` |
| health_table::finding_b_a_suppress_before_the_last_edit_s_counts | 509.972 | 749.781 | 4,654 | 9,276 | 0 | 36 | `0203c5ceadd415a5776fd223e1726c28d103f4d0ec9b7d51816d4894e26cfed4` |
| health_table::finding_c_a_cancel_after_the_counts | 416.524 | 704.286 | 5,352 | 9,276 | 0 | 36 | `4f01484babcb1995e4d7785ed5840fe01369930ca35ba1596106276c0fbb80ba` |
| health_table::finding_c_a_selection_after_the_counts | 417.207 | 762.359 | 5,352 | 9,276 | 0 | 36 | `ea4586db62a48d82b6b95c7689225e66d275bc4da524acc5c7c61d8360e091f5` |
| health_table::finding_d_a_sketch_s_cue | 439.846 | 892.565 | 5,750 | 9,276 | 0 | 36 | `35a8f37fe99c1ba422819e8f4d905647003be54938183ed5c62d3f05f88a6b95` |
| health_table::finding_d_delete_s_question | 415.657 | 744.680 | 5,352 | 9,276 | 0 | 36 | `83f2bce4c9cc795394f0c3939491869c7b3d3c9c46e221d82bd9534127a372d6` |
| health_table::finding_d_new_s_question | 419.161 | 670.488 | 5,155 | 12,978 | 0 | 48 | `1975c49ff58c09d71afeb948f5acf0816f316b0f8f8bd3e9b2fdb01f39021873` |
| health_table::finding_d_new_while_a_short_count_arrives | 5.051 | 14.493 | 66 | 77 | 0 | 22 | `3b57f1ead040faa45887f302fac2060719d4c20fc0950f7211fa81c81a5ce9c3` |
| health_table::health_a_failing_part_beside_a_part_that_only_waits | 234.595 | 358.312 | 0 | 8,411 | 0 | 333 | `a2d06ea5d140d279d7a7a45ee00b0f4f7299c2b9854d15de4505e2b5f025ab8f` |
| health_table::health_a_failing_row_and_a_suppressed_row | 22.547 | 30.222 | 0 | 2,362 | 192 | 465 | `4978f50adb10cb48e19c6712d5e28193eb375d1db658e5699a273dda89c2955b` |
| health_table::health_a_failing_row_in_the_middle | 281.800 | 211.327 | 0 | 19,212 | 191 | 315 | `9fad0e763dd7fa95a13abcc3967a4d4f608250b321ae8a70161d67787ba5a94e` |
| health_table::health_five_failing_parts | 874.151 | 1,035.907 | 0 | 1,166 | 27 | 309 | `2b56a58005be064d39821fceaeb8cb4695f1f77f7fe569b83bbe17319f11cde4` |
| health_table::health_one_part_nothing_failing | 211.914 | 138.440 | 0 | 7,974 | 19 | 201 | `b10affca30e0184a82305d05d39e0f2d6508e8e1ba6f0bc3edc1ef10013159cc` |
| health_table::health_rolled_back_above_the_failure | 263.958 | 189.512 | 0 | 14,091 | 39 | 333 | `2bdea57ec22b2aa66b2948a1c5ccabb200f6282f08a8c567d10bd7294248189e` |
| health_table::health_rolled_back_below_the_failure | 224.756 | 145.650 | 0 | 13,175 | 100 | 378 | `c776da32f900e7310360d3c6dd03f9af8eab3ecd15514ee6e3e9c94b9a7908b2` |
| health_table::health_the_first_row_failing | 184.230 | 106.857 | 0 | 4,168 | 0 | 255 | `103e85cd53ee24b0f4893f5c7692c8cac4bbb15e0aa92debc97854a1275910c7` |
| health_table::health_the_last_row_failing | 174.201 | 184.367 | 0 | 365 | 0 | 303 | `64a0f4af92a9c90602ae398200a65071455ab61a1f74e7f570053b71908f4cf2` |
| health_table::health_three_failing_parts | 548.795 | 687.131 | 0 | 764 | 8 | 309 | `f370bb8b16b37c29dcfa1a0753e947e3dba0afbeb5cffd09bb521bd413ff4105` |
| health_table::health_two_parts_failing_alike | 600.276 | 662.854 | 0 | 23,548 | 234 | 399 | `bf980d6d0def5e550c3ee2db9a507395f5cb52cc6c957e8b6c4ad164de29c716` |
| health_table::health_twofail_as_saved | 8.175 | 7.882 | 0 | 1,105 | 263 | 237 | `9363c3ac2c2f02ca6428e788d20c68ef7ea9ee5c3289e1187ddc40cd77b76e84` |
| health_table::health_twofail_built | 21.498 | 22.077 | 0 | 1,368 | 255 | 279 | `3db3898582ad5d99ead0dee4ffacba72d8e9f9f1b72dd9a0b4982e2917bf1f9e` |
| health_table::new_s_question_keeps_the_bar_while_a_failure_arrives_in_every_order | 90.005 | 66.697 | 2,030 | 2,482 | 21 | 77 | `e5325fc2ad60ce7b0916c21644d8d6ac35ad7473d1ee2bef3f7fc81701dfb6b8` |
| health_table::nothing_of_a_part_is_shown_when_no_row_of_it_built | 0.000 | 0.000 | 0 | 0 | 0 | 1 | `15922b296562cd7522aeef1922f661496155f1b76906e136f56bd66927e73cb0` |
| health_table::notices::a_repeat_that_adds_nothing_is_said_in_every_order | 0.560 | 0.513 | 20 | 0 | 0 | 33 | `c8fb58a76b006e3b87ac526704a90264e08a153952a7badc657c98b9d3dd915d` |
| health_table::notices::an_unheld_end_among_the_three_said_leaves_a_union_counted_in_every_order | 1.549 | 1.118 | 10 | 84 | 0 | 33 | `ea0904a5c0023e5059e8deb22c7f1084c7773a5fbb6332299411829d5316b975` |
| health_table::notices::an_unheld_end_that_is_the_fourth_notice_is_counted_and_not_said_in_every_order | 65.418 | 57.443 | 637 | 693 | 0 | 44 | `9b25249330649601075c45e81789283790ae2cef70987fdbde6249f15de8218f` |
| health_table::notices::combine_warnings_past_three_are_counted_in_every_order | 1.682 | 4.400 | 90 | 0 | 0 | 66 | `da34805ce0a937cd2ea134b9839718fe5dafbc6759a74de90ba04a4ae212bbfe` |
| health_table::notices::selecting_a_short_row_says_its_count_once_without_its_name | 0.458 | 0.626 | 0 | 13 | 0 | 3 | `29be5d05e37d967fe127f1d777f1e3cd4bdb367f6c15b9014b83e3c0125bcc29` |
| health_table::the_cost_of_one_edit_of_a_thirty_row_part | 0.000 | 0.000 | 0 | 0 | 0 | 1 | `5b0460a733c43d92526c101982d83883694a2361f96a44e6d516a3e09bc0ac14` |
| health_table::the_reviewers_findings_in_every_order | 145.507 | 131.338 | 1,749 | 3,602 | 89 | 209 | `978a89f6668f6247487c4bb1436e81ce1004417c81d11a7dc0822069baa975f6` |
| health_table::twofail_steps_status_by_status | 0.120 | 0.099 | 0 | 28 | 4 | 7 | `432bdedd22112c1381d28685c8cce463421c5dd2dcd9dd1d8d8039747f1991e9` |
| meanings::a_typed_value_belongs_to_the_axis_dimension_as_it_was | 19.999 | 16.128 | 54 | 2,155 | 0 | 44 | `0bffcef0c1b9c5872e2fc07079f07a80a8ac13532ff9527f4a1ccee8e1a087f9` |
| meanings::a_typed_value_belongs_to_the_chamfer_as_it_was | 8.966 | 6.096 | 54 | 686 | 0 | 14 | `01ffbbfb02b5df6f03a573374ed26f7030a373d510cf34a01db2c9a427881fdc` |
| meanings::a_typed_value_belongs_to_the_cylinder_hole_as_it_was | 11.176 | 10.717 | 42 | 4,240 | 3 | 82 | `d87fc0eb07c1d35664b57eb789e8889a569d2434d562cd998caa60110635e358` |
| meanings::a_typed_value_belongs_to_the_extrude_as_it_was | 11.024 | 7.190 | 54 | 1,659 | 18 | 23 | `ee2342f0b1b4eef6c417ee2d2f4f837b7bab124ede8f2ffa760132bab4ba8306` |
| meanings::a_typed_value_belongs_to_the_extrude_cut_as_it_was | 9.478 | 6.751 | 41 | 1,166 | 0 | 23 | `bbaf4a4071d5fc331dfd7f7d97b8d905cc11969e6538f26c3e604c92357d602d` |
| meanings::a_typed_value_belongs_to_the_fillet_as_it_was | 7.447 | 5.316 | 54 | 740 | 3 | 14 | `23f62afdb7749fb958e93bba25ed99aff0733675c940ba17c9cf3958f8a0ef1d` |
| meanings::a_typed_value_belongs_to_the_mirror_as_it_was | 8.644 | 6.331 | 54 | 1,233 | 12 | 23 | `7e90a68aeeb8d35339c1ee4da3f3193b10ea6b44bb0cd386de38987cc43138bd` |
| meanings::a_typed_value_belongs_to_the_pattern_as_it_was | 7.253 | 4.720 | 42 | 1,689 | 6 | 36 | `b60302cbe844e6574ea9bc9d8d0e08f2c5496bc591ba0a84d778d9900ade62e3` |
| meanings::a_typed_value_belongs_to_the_pattern_in_two_directions_as_it_was | 7.818 | 6.827 | 42 | 2,874 | 3 | 58 | `628acf6409c25e6b9405e838893d00c53bc838b2d70099ddff81b8268268911f` |
| meanings::a_typed_value_belongs_to_the_revolve_as_it_was | 13.993 | 9.403 | 42 | 1,352 | 0 | 31 | `8b664a1bd789ea4eb56f5e612146ea46e7bb0e0d4bcf65cfa057aa47d15ca0d8` |
| meanings::a_typed_value_belongs_to_the_sketch_hole_as_it_was | 69.234 | 49.486 | 54 | 4,008 | 20 | 77 | `110c3dea83b14720eadabd4213929f1f51c80b4f60bfe936c12aa743c08ed61c` |
| meanings::a_typed_value_is_kept_through_what_does_not_change_its_meaning | 9.283 | 5.912 | 0 | 274 | 0 | 11 | `f4cadf6c93fd456841f96007fcff8977903f57495d06f2ed07d68cab216378a9` |
| meanings::every_check_box_of_the_properties_panel_is_a_control_of_its_rows | 0.000 | 0.000 | 0 | 0 | 0 | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| meanings::every_panel_of_the_table_is_run | 0.000 | 0.000 | 0 | 0 | 0 | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| orders::a_box_whose_fillet_and_hole_fail_shows_the_box_in_every_order | 3.693 | 5.489 | 71 | 198 | 38 | 33 | `56abbf7b19507a9c15077b1675869c277f2877b6cafc98c373f49607dafa4e94` |
| orders::a_failing_part_that_is_not_shown_is_named_in_every_order | 102.208 | 98.535 | 1,252 | 1,796 | 58 | 42 | `31fb796b2b4cca25ac9ecea45ed76fcc560f761d3b2f0eb1d41c172474734918` |
| orders::a_first_solid_beside_another_failing_part_in_every_order | 195.821 | 166.970 | 26 | 5,779 | 0 | 98 | `9c3b0bf7dd61a4d5059e48410f4ed6afefdca0d60e27de173558723eb7be401c` |
| orders::a_first_solid_that_cannot_build_in_every_order | 36.188 | 24.006 | 0 | 693 | 0 | 33 | `aabd249517b39e77cec166058d1d4dc83b3a09593843321998f9fdddf70f3bc1` |
| orders::a_name_with_a_full_stop_is_said_whole_in_every_order | 113.033 | 115.425 | 1,254 | 2,662 | 56 | 56 | `ae54d71b9ec66bb86d4c9efd64880cdc133a71e60ae08b5e4b123a58cdb65d80` |
| orders::a_part_with_two_causes_in_every_order | 47.374 | 38.131 | 1,112 | 745 | 0 | 22 | `8a46f76069f879e212ed1184413b4afb973c3540ecee64507cc2fe2a57559039` |
| orders::a_receipt_that_holds_the_parts_words_stands_in_every_order | 35.302 | 26.176 | 0 | 693 | 0 | 22 | `adc050f47a2959a836718a71135f76c27defb54da9b997506db3b54205d0f96e` |
| orders::a_rolled_back_union_whose_tool_fails_shows_its_stock_in_every_order | 285.130 | 262.111 | 119 | 449 | 1 | 33 | `415cd4ce1f88419635d4a3026dfbaa61a9a28fb1fe260da10616f4de53fcb999` |
| orders::rolled_back_above_a_feature_that_fails_names_it_in_every_order | 42.125 | 33.848 | 511 | 787 | 0 | 33 | `f4e3f32e45e3e31a0f7f56209747a8a2d46d1f7c51a7ceb06a18a3f3237e415f` |
| orders::the_part_not_rolled_back_names_its_failure_once_in_every_order | 46.391 | 38.993 | 1,015 | 745 | 0 | 22 | `1f31724523b6f34a9b371648fb15d7bed14c85ffbc8969b67d63efb6fda2ffc1` |
| orders::the_redrawn_link_shows_the_row_that_built_in_every_order | 79.212 | 58.489 | 1,711 | 20 | 13 | 11 | `ff1d69372b50d7f15916bb0d1a7f523abd23fa568a27d9fc9b9d82df5f9b5ead` |
| orders::the_status_counts_the_waiting_rows_in_every_order | 96.591 | 109.171 | 0 | 3,537 | 0 | 84 | `d491a7bf0308a6f862d3bc6b3a3152fc0e87bc6ab068a3c65d94ccee61944a90` |
| orders::three_parts_that_fail_in_one_edit_are_all_named_in_every_order | 180.525 | 279.797 | 1,495 | 2,133 | 222 | 48 | `23d751066ec8e46d498ff2decc0cdd45c9472d5e52c269f839622fa9693f0136` |
| orders::two_failures_one_above_and_one_below_the_bar_in_every_order | 43.834 | 49.344 | 511 | 787 | 0 | 33 | `f4e3f32e45e3e31a0f7f56209747a8a2d46d1f7c51a7ceb06a18a3f3237e415f` |
| orders::two_parts_that_fail_alike_are_both_said_in_every_order | 142.155 | 239.676 | 1,157 | 2,100 | 29 | 42 | `d003b4583695b0fd2690820b9ce6d2d02b7cee7408e2bfec9089e9ca5fde7d60` |
| orders::two_parts_that_fail_in_one_edit_are_both_named_in_every_order | 242.190 | 295.283 | 4,136 | 5,249 | 1,174 | 84 | `80eeb3b562e13ae4f2ecd6ca921be2031a9578689deaf8ddcbf14aef3e094b56` |

## Reproduction and scope

The branch merged `a8d0d7cd` at `f9051983`. Head `c2ba64c49a939786f880b43122de92cf2f48049e` adds only opt-in measurement since that merge. The changelog matches the requested main revision byte for byte. All six name lists share SHA-256 `5aaa51627bf3d0025641909ee58ca25b7c8cdebee63521ff2cb6fc50d4aa5a72`. There were no removals. The 20 added sketch tests are in `post/added.txt`.

Build and run commands are in `post/build.sh`, `post/run.sh` and `post/whole.sh`. Raw results are in `post/nall.txt`, `post/pall.txt` and adjacent directories. Recompute with `python3 post/compare.py` and `python3 post/tables.py`. The off-by-default feature uses the macOS thread hook with `RUSTC_BOOTSTRAP=solid`. The default release app built with the existing unused row_notes warning. Fourteen narrow default-build checks passed. No whole app crate, unrelated crate suites, demos, fault switches or volume run in this continuation. No user-visible app was launched.
