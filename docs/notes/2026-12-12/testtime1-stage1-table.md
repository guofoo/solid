# Where the app tests spend CPU

Measured on 2026-12-12 at `cae3aa1ee94e536c3c476abe860e5fd68c75fdf7` on `testtime1`, based on `c3f1a445`. Only the opt-in counters differ from the base. All figures below are CPU seconds or counts. The whole crate passed once with counters enabled. The main binary passed **1,130** tests and ignored two. Seven integration tests passed and two were ignored. The 1,132 main test names match byte for byte before the change, with the feature enabled and with it disabled. The two ignored main tests passed separately and appear below the main table.

**30,609.35 CPU s** from `/usr/bin/time -p` (28,852.53 user and 1,756.82 system), **30,260.88 s** attributed to main tests (98.86%), **348.47 s** outside that accounting. That gap includes Cargo, libtest outside the measured threads, integration binaries and their CLI children, recording and thread teardown after the last clock read, and any workers still alive at process exit. It is unallocated. No second whole run. The supplied historical CPU totals of 37,176, 42,775 and 47,930 were on other heads.

The 70 status tests used **26,036.80 s**, 86.04% of attributed CPU. The other 1,060 used 4,224.08 s. Status loops alone spent **12,351.67 s** on unchanged rounds and instrumented waits. Exact requests in these tests used **11,975.81 s**, including **11,095.45 s** in repeated successful bodies with a document key.

## Where to start

1. **Wait for worker notifications in the test harness first.** The status ceiling is 10,323.71 s in rounds where the take changed nothing, plus 2,027.95 s in measured wait paths, or **12,351.67 s**. Preserve the first poll, each meaningful take and oracle, the final drain, revision checks and the existing named timeout. A missing wake, coalescing two published answers, releasing a held kind, or checking only the last status can hide a fault. The gate may await several kinds. A preview must be polled before exact refinement can proceed. This is the largest measured single opportunity and leaves geometry untouched.
2. **Remember successful exact answers in a test process.** 360,765 strictly matched bodies cost **11,489.68 s** across the binary. Start with the 347,180 status hits (11,095.45 s). Avoid caching cancellations, timeouts, refusals and STEP side effects. A key missing names, placement, resolution mode, rollback or settings can return a correct volume with the wrong picks. A shared mesh may have lazily filled fields. Scope mutable state per test and retain actual preview, exact, retry and gate delivery semantics. The engine already has per-engine graph meshes (`exact.rs`, graph key plus tags, hole row and combination, aged by batch), per-worker kernel steps and meshes, and a process-wide 64-entry weak list keyed by `Solid` for command reuse. Display engines do not opt into that list's lookup. A fresh cell loses its per-engine caches. No product change is proposed without design review.
3. **Build each settled starting fixture once.** After the first start per test and named fixture, 1,158 repeated health setups cost **10,198.00 s** (5,036.62 s on the test thread plus 5,161.38 s in exact calls submitted to workers). Of these, the 13-document grid alone costs 7,824.90 s in repeats. Copy undo and redo history, IDs, suppression, visibility, placements, names, rollback, failures, pending revisions, receipts and selection. Give every cell its own UI, drafts, focus, workers, queues and gate. The first action may deliberately race a pending answer, so the estimate excludes quick openings, meanings and the orders module. Repeat calls in orders add 2,295.38 s of exposure, including starts that are not settled.

These are measured costs exposed to removal, before lookup, copying and wakeup costs. They overlap. Health setup alone contains 4,678.27 s of unchanged polling and 5,132.01 s of repeated successful exact calls. No single candidate reaches a two-thirds reduction. No optimization or fault switch was tried.

## Accounting and comparison

The macOS test initializer installs a Rust spawn hook on the harness thread. The name of each libtest child identifies its test. Descendants inherit the full test name at spawn, including unnamed scoped threads, preview, refinement, command and B-rep workers. At thread exit the HAL thread CPU clock supplies its own cumulative CPU. A worker is charged to its creator, including shutdown. A reused process-wide worker would stay with its first owner. The exact workers measured here are instantiated per engine. Same-name child harnesses are folded into the parent test row (4.65 s across 14 child files). Repeat history resets per process. Test s plus Children s equals CPU s before rounding. Across 41,140 thread records, test threads used 14,662.06 s and their descendants 15,598.82 s, including 14,204.20 s in 10,311 B-rep threads.

**Contention.** Each display worker owns its queue and creates its own refiner. Each `Exact` owns an engine and that engine lazily spawns a B-rep thread. Of 408,730 requests, 386,196 began while another test had an outstanding exact request, with four different tests in flight on 187,461 entries. These counts show overlap. They cannot establish simultaneous execution on cores. The shared Makepad admission budget reported 17 slots and a background limit of 15. All 94 refresh-test snapshots showed zero parked admissions, through 98,256 visible and 1,225,236 background admissions. There are shared mutexes, including `exact::kept`, the CPU budget and the counter output file. No lock hold times were measured. The evidence supports competition for processors between active polling and independent workers, with per-job waits including the display quiet period, and gives no evidence of a single serial build queue. It cannot explain the older unrestricted runs conclusively.

**Exact calls.** A call is one entry to the guarded `Exact::build` path in `MeshEngine::exact_until`, including subrecipes, retries and existing cache hits. Fused and separate attempts inside a call stay together. WorkTime deltas include the coordinator and the kernel's charged work. They overlap the thread totals and exclude separate queries, preview evaluation and worker teardown. There were 393,779 successful outputs, 8,738 errors, 5,590 unsupported outcomes, 604 cancellations and 19 timeouts. These were individual engine outcomes within passing tests.

**Identity.** The root, nested and failed-history paths capture SHA-256 of `Document::to_json()` at submission, rollback anchor, and target body ID. Add the SHA-256 of the prepared `Solid` debug representation with tags, imported or embedded STEP text digests, the CPU allowance, next-face request, kept-body reuse and STEP exchange flags. Compare within the same process and build. Revision numbers, worker identity and delivery order are excluded. A repeat requires an earlier completion sequence number smaller than the new entry number, then the same successful output fingerprint. That SHA-256 covers exactness, bounds, display extents, centre, volume, area, face and edge names, captures, vertex and normal bits, triangle indices, face and edge membership and sharp edges. This comparison covers the visible geometry and naming evidence. It cannot prove equality of all private fields or side effects, or exclude a hash collision.

391,069 calls carried document context. The other **17,661** were direct recipes or submissions outside those paths. They count as calls and never as document repeats. Strict repeats are therefore a lower bound. **Repeat** means successful document repeats only. **Error repeat** separately counts 8,201 identical returned error fingerprints (46.90 s). Together there were 368,966 matches. No conflicting successful or returned-error signature occurred among comparable document keys. Unsupported outcomes, cancellations and timeouts have no comparable signature. **Recipe repeat** relaxes the document, rollback and target-ID check, retaining the prepared input, flags and successful signature. Those 390,933 matches (12,447.25 s) are diagnostic only. No reuse safety follows from them.

**Two matching builds.** `full/19562.tsv` recorded nested body 9 with rollback None. The first completed at event 19276 before the second began at 23592. Both returned the same volume, 2856 triangles, and bounds `Some([[-50.0, -2.220446049250313e-16, -25.000000000000007], [50.0, 65.0, 25.000000000000007]])`.

| Test | Start | Finish | CPU s | Volume mm³ |
| --- | ---: | ---: | ---: | ---: |
| `refresh::tests::a_failure_in_the_last_feature_and_two_in_one_round_are_named_as_they_are` | 19252 | 19276 | 0.445937 | 97285.52224018818 |
| `refresh::tests::health_table::a_notice_is_said_in_the_take_the_tree_shows_it_while_a_long_build_is_pending_chamfer` | 23592 | 23624 | 0.557957 | 97285.52224018818 |

- Document SHA-256 `2406d5ef69ba8de6d6d25db20b288235507966fd1cb5c9d8936341631956b230`
- Prepared input SHA-256 `abec923294783e9eaa89c220b11abc9fd2f130ac128b53a43bce43658119ed5e`
- Body SHA-256 `cee44c0de5ba2102498adb69789843f01920919947859caf6cc7ebff26d3bdb5`

## CPU by area

The clock switches between exclusive phases per thread. Round includes the ordinary take loop, tree and status sampling, notices and yielding. Unchanged is an inclusive subset of Round measured across nonterminal iterations with no change in the existing TAKES counter. Wait covers whole-answer and history waits, intervals with no releasable answer, file waits, the meanings history helper and circular-pattern drain. Some of those perform useful work. Gate is remaining order and long-build logic. Poll s in other tables is Unchanged plus Wait, an estimate of avoidable work only where instrumented. A zero elsewhere can mean an uninstrumented loop. Mesh covers triangle previews. Solver covers sketch solve. JSON covers document to_json and from_json. Window is widget construction. Observe is fingerprint work including its own serialization. Other includes kernel work, app logic, harness and uninstrumented waits. Exact s is a separate view and must not be added to these phases.

| Area | Round | Unchanged | Wait | Gate | Mesh | Solver | JSON | Window | Observe | Other |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Health including notices | 9,401.237 | 8,923.174 | 1,752.299 | 1.144 | 32.101 | 2.508 | 0.304 | 80.028 | 154.033 | 10,813.245 |
| Orders | 1,113.536 | 1,059.478 | 270.029 | 0.624 | 8.038 | 0.312 | 0.078 | 15.030 | 9.858 | 1,716.640 |
| Meanings | 358.782 | 341.060 | 5.627 | 0.000 | 0.414 | 0.211 | 0.096 | 5.116 | 6.244 | 289.265 |
| All three | 10,873.555 | 10,323.712 | 2,027.955 | 1.768 | 40.553 | 3.032 | 0.478 | 100.174 | 170.135 | 12,819.150 |
| Outside these | 116.304 | 110.792 | 68.765 | 0.002 | 332.946 | 90.929 | 2.778 | 847.335 | 7.503 | 2,757.519 |
| All | 10,989.859 | 10,434.504 | 2,096.720 | 1.770 | 373.499 | 93.961 | 3.256 | 947.509 | 177.638 | 15,576.669 |

The status tests yielded 6,155,923,165 times in the measured paths, including 2,278,832,225 unchanged rounds. In the most expensive test, `refresh::tests::health_table::health_five_failing_parts`, the 2,034.68 s included 1,015.89 s of unchanged polling and 941.60 s of exact calls. The third most expensive test, the visit table, runs four scoped source threads. Its own `until` loop was outside the whole-run wait spans. A separate private archive of this head added only that span and a yield counter (`visit.diff`). It passed with 926.50 s in signal handling, checking and yielding across 71,290,639 yields, 756.36 s of exact calls and 100.30 s of preview mesh, out of 1,856.90 s attributed (1,931.23 s external). These numbers are not folded into the full run.

## Three costliest tests with the counters off and on

Each pair is an isolated release test by exact name under the same four-thread environment. Builds were warmed first. All twelve passed. First pass ran 1 off/on, 2 on/off, 3 off/on. Second pass reversed that sequence. Columns show user plus system CPU from the external timer. The change compares summed on against summed off.

| Test | Off 1 | On 1 | Off 2 | On 2 | Change |
| --- | ---: | ---: | ---: | ---: | ---: |
| `refresh::tests::health_table::health_five_failing_parts` | 1,159.07 | 1,319.71 | 1,792.92 | 1,476.84 | -5.27% |
| `refresh::tests::health_table::health_two_parts_failing_alike` | 891.84 | 1,385.06 | 931.85 | 1,156.54 | +39.37% |
| `visit::tests::body_timing::every_visit_tool_on_a_measured_body_has_one_saved_outcome_and_settled_receipt` | 1,781.46 | 1,558.17 | 1,495.60 | 1,473.43 | -7.49% |
| Total | 3,832.37 | 4,262.94 | 4,220.37 | 4,106.81 | +3.94% |

8,052.74 s off and 8,369.75 s on, a difference of 317.01 s. The spread includes load, interleavings and observer effects. This variability makes the aggregate unsuitable as a correction factor. Observe omits poll clock reads, thread reporting and indirect scheduling effects.

## Twenty highest CPU totals

| Rank | Test | CPU s | Test s | Children s | Exact s | Poll s | Calls | Repeat | Repeat s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | `refresh::tests::health_table::health_five_failing_parts` | 2,034.68 | 1,085.71 | 948.97 | 941.60 | 1,015.89 | 2095 | 1213 | 914.84 |
| 2 | `refresh::tests::health_table::health_two_parts_failing_alike` | 1,547.56 | 778.00 | 769.56 | 756.88 | 734.09 | 26938 | 23816 | 619.45 |
| 3 | `visit::tests::body_timing::every_visit_tool_on_a_measured_body_has_one_saved_outcome_and_settled_receipt` | 1,428.70 | 0.00 | 1,428.70 | 583.54 | 0.00 | 13677 | 6192 | 270.49 |
| 4 | `refresh::tests::health_table::health_three_failing_parts` | 1,335.52 | 737.57 | 597.95 | 591.70 | 673.43 | 1337 | 776 | 574.42 |
| 5 | `refresh::tests::health_table::finding_b_a_suppress_before_the_last_edit_s_counts` | 1,218.35 | 643.54 | 574.81 | 508.55 | 623.54 | 14112 | 13930 | 497.68 |
| 6 | `refresh::tests::health_table::finding_d_a_sketch_s_cue` | 1,160.79 | 635.74 | 525.05 | 433.99 | 617.09 | 15240 | 15026 | 430.17 |
| 7 | `refresh::tests::health_table::finding_d_new_s_question` | 1,156.24 | 634.18 | 522.07 | 432.64 | 613.73 | 18480 | 18134 | 429.10 |
| 8 | `refresh::tests::health_table::finding_c_a_cancel_after_the_counts` | 1,112.73 | 620.25 | 492.48 | 407.90 | 599.69 | 14628 | 14628 | 407.90 |
| 9 | `refresh::tests::health_table::finding_b_a_rename_before_the_last_edit_s_counts` | 1,091.36 | 600.59 | 490.77 | 406.34 | 580.78 | 14628 | 14628 | 406.34 |
| 10 | `refresh::tests::health_table::finding_d_delete_s_question` | 1,088.57 | 589.50 | 499.07 | 412.83 | 570.93 | 14628 | 14628 | 412.83 |
| 11 | `refresh::tests::health_table::finding_c_a_selection_after_the_counts` | 1,069.24 | 575.67 | 493.57 | 408.62 | 556.81 | 14628 | 14628 | 408.62 |
| 12 | `refresh::tests::health_table::finding_b_a_failing_size_before_the_last_edit_s_counts` | 987.38 | 489.53 | 497.86 | 443.63 | 472.74 | 15720 | 15292 | 434.50 |
| 13 | `refresh::tests::health_table::a_notice_is_said_in_the_take_the_tree_shows_it_while_a_long_build_is_pending_mirrors` | 949.77 | 367.17 | 582.60 | 467.45 | 357.18 | 19653 | 19446 | 463.10 |
| 14 | `refresh::tests::health_table::an_unheld_end_is_health_on_a_sketch_in_every_order` | 934.64 | 327.61 | 607.03 | 603.53 | 314.21 | 5313 | 5083 | 575.47 |
| 15 | `refresh::tests::health_table::a_full_count_is_the_tree_s_and_its_own_receipt_s_in_every_order` | 894.69 | 366.96 | 527.73 | 452.31 | 348.66 | 15895 | 15450 | 432.76 |
| 16 | `refresh::tests::health_table::health_a_failing_row_in_the_middle` | 672.87 | 348.29 | 324.59 | 319.19 | 329.72 | 21248 | 19810 | 307.78 |
| 17 | `refresh::tests::health_table::health_rolled_back_above_the_failure` | 601.46 | 307.46 | 294.01 | 290.19 | 291.03 | 14894 | 14199 | 284.35 |
| 18 | `refresh::tests::health_table::health_rolled_back_below_the_failure` | 562.66 | 303.01 | 259.65 | 256.05 | 285.93 | 14479 | 13522 | 247.30 |
| 19 | `refresh::tests::health_table::health_a_failing_part_beside_a_part_that_only_waits` | 513.63 | 272.23 | 241.41 | 237.50 | 254.13 | 10480 | 8411 | 233.69 |
| 20 | `refresh::tests::orders::a_rolled_back_union_whose_tool_fails_shows_its_stock_in_every_order` | 489.86 | 190.23 | 299.63 | 295.21 | 180.10 | 677 | 578 | 267.11 |

## Module totals

The first table groups nested tests with their status module. The second uses the immediate module of each test, counted exactly once.

| Module | Tests | CPU s | Test s | Children s | Poll s | Exact s | Calls | Repeat | Repeat s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `refresh::tests::health_table` | 40 | 22,236.90 | 11,308.65 | 10,928.25 | 10,675.47 | 9,984.65 | 298181 | 280590 | 9,375.81 |
| `refresh::tests::orders` | 16 | 3,134.14 | 1,402.56 | 1,731.58 | 1,329.51 | 1,706.44 | 48991 | 43826 | 1,532.31 |
| `refresh::tests::meanings` | 14 | 665.76 | 370.47 | 295.28 | 346.69 | 284.73 | 28581 | 22764 | 187.34 |
| All status | 70 | 26,036.80 | 13,081.69 | 12,955.11 | 12,351.67 | 11,975.81 | 375753 | 347180 | 11,095.45 |
| All other | 1060 | 4,224.08 | 1,580.37 | 2,643.71 | 179.56 | 1,680.28 | 32977 | 13585 | 394.22 |
| All measured | 1130 | 30,260.88 | 14,662.06 | 15,598.82 | 12,531.22 | 13,656.09 | 408730 | 360765 | 11,489.68 |

| Module | Tests | CPU s | Test s | Children s | Poll s | Exact s | Calls | Repeat | Repeat s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `refresh::tests::health_table` | 35 | 22,090.15 | 11,235.23 | 10,854.92 | 10,607.00 | 9,912.06 | 296572 | 279043 | 9,306.34 |
| `refresh::tests::orders` | 16 | 3,134.14 | 1,402.56 | 1,731.58 | 1,329.51 | 1,706.44 | 48991 | 43826 | 1,532.31 |
| `visit::tests::body_timing` | 3 | 1,430.62 | 0.03 | 1,430.59 | 0.00 | 585.38 | 13727 | 6192 | 270.49 |
| `refresh::tests::meanings` | 14 | 665.76 | 370.47 | 295.28 | 346.69 | 284.73 | 28581 | 22764 | 187.34 |
| `visit::tests::menus` | 1 | 412.65 | 392.66 | 19.99 | 0.00 | 12.87 | 1741 | 0 | 0.00 |
| `history::lost_picks_tests` | 2 | 379.71 | 170.65 | 209.06 | 0.00 | 203.55 | 4105 | 2594 | 4.96 |
| `patterns::tests::circular_axis` | 5 | 265.49 | 56.28 | 209.22 | 37.74 | 183.05 | 1358 | 77 | 5.89 |
| `visit::tests` | 4 | 226.53 | 211.33 | 15.20 | 0.60 | 13.85 | 585 | 9 | 0.03 |
| `mass_properties` | 14 | 179.67 | 177.46 | 2.20 | 0.00 | 2.22 | 23 | 0 | 0.00 |
| `tests::new_features` | 5 | 166.51 | 1.12 | 165.39 | 0.02 | 149.37 | 681 | 192 | 29.68 |
| `refresh::tests::health_table::notices` | 5 | 146.75 | 73.42 | 73.33 | 68.48 | 72.59 | 1609 | 1547 | 69.47 |
| `refresh::tests` | 12 | 142.16 | 62.41 | 79.74 | 58.31 | 77.74 | 2079 | 1631 | 32.07 |
| `patterns::tests::circular_axis::reference_kinds` | 3 | 118.51 | 13.32 | 105.19 | 12.09 | 101.68 | 246 | 61 | 7.92 |
| `sketch_tools::square_tests::landing` | 5 | 109.27 | 106.11 | 3.16 | 9.62 | 1.20 | 434 | 0 | 0.00 |
| `refresh::tests::seed_off` | 1 | 105.29 | 46.68 | 58.62 | 44.03 | 51.00 | 1900 | 1373 | 22.39 |
| `export::tests` | 12 | 78.84 | 3.53 | 75.31 | 0.00 | 40.62 | 1068 | 0 | 0.00 |
| `delete_question::tests` | 7 | 73.28 | 27.39 | 45.89 | 0.00 | 45.53 | 141 | 36 | 0.02 |
| `patterns::tests` | 57 | 56.64 | 2.19 | 54.45 | 0.02 | 53.36 | 495 | 0 | 0.00 |
| `dimension_edit::tests` | 15 | 53.05 | 52.25 | 0.80 | 0.06 | 0.00 | 1 | 0 | 0.00 |
| `sketch_tools::trial_tests` | 7 | 38.50 | 38.50 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `edge_edit::tests` | 27 | 37.10 | 16.41 | 20.69 | 0.00 | 20.53 | 694 | 36 | 0.21 |
| `refresh::tests::drafts` | 11 | 34.05 | 12.98 | 21.07 | 9.88 | 20.78 | 1101 | 1018 | 19.08 |
| `finish::tests` | 80 | 30.34 | 4.46 | 25.87 | 0.00 | 25.86 | 441 | 3 | 0.06 |
| `visit::tests::boolean_delete` | 1 | 24.16 | 5.29 | 18.87 | 0.00 | 14.64 | 9 | 0 | 0.00 |
| `history::failed_marks` | 1 | 20.37 | 16.26 | 4.12 | 0.00 | 4.00 | 544 | 345 | 1.39 |
| `sketch_trim::tests::exits` | 1 | 17.88 | 17.88 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `sketch_tools::relations::close_tests` | 29 | 16.77 | 10.42 | 6.35 | 0.17 | 6.42 | 75 | 0 | 0.00 |
| `sketch_tools::on_curve::tests::review` | 10 | 16.54 | 15.86 | 0.68 | 0.00 | 0.59 | 194 | 0 | 0.00 |
| `visit::tests::face_fields` | 2 | 15.28 | 11.74 | 3.54 | 0.02 | 3.43 | 86 | 0 | 0.00 |
| `sketch_ui::picking::click_table` | 1 | 14.12 | 14.12 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `sketch_tools::stay_tests` | 19 | 13.89 | 13.89 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `visit::tests::history_delete` | 1 | 13.35 | 12.18 | 1.17 | 0.00 | 0.24 | 100 | 0 | 0.00 |
| `combine::tests` | 16 | 10.66 | 0.20 | 10.46 | 0.00 | 10.26 | 68 | 0 | 0.00 |
| `measurement::tests::machined_part` | 3 | 10.54 | 0.29 | 10.25 | 0.00 | 10.28 | 15 | 0 | 0.00 |
| `features::cut_part_tests` | 4 | 9.46 | 4.55 | 4.91 | 0.00 | 4.69 | 73 | 0 | 0.00 |
| `combine` | 14 | 8.12 | 5.13 | 2.98 | 0.00 | 2.97 | 37 | 8 | 0.01 |
| `sketch_tools::square_tests::squared_clicks` | 3 | 8.10 | 7.94 | 0.16 | 0.59 | 0.00 | 0 | 0 | 0.00 |
| `disk::window_tests` | 10 | 7.12 | 7.09 | 0.03 | 6.08 | 0.00 | 0 | 0 | 0.00 |
| `export` | 2 | 6.34 | 0.09 | 6.25 | 0.00 | 6.27 | 14 | 0 | 0.00 |
| `patterns::tests::source_timing` | 3 | 6.17 | 2.03 | 4.15 | 0.00 | 2.49 | 272 | 0 | 0.00 |
| `history::tests` | 23 | 5.36 | 1.21 | 4.15 | 0.00 | 4.15 | 84 | 9 | 0.02 |
| `working_files::tests` | 40 | 4.87 | 4.50 | 0.37 | 0.10 | 0.00 | 0 | 0 | 0.00 |
| `commands::picking::tests` | 21 | 4.67 | 2.44 | 2.23 | 0.00 | 1.74 | 47 | 0 | 0.00 |
| `worker_failures::tests` | 4 | 4.23 | 1.93 | 2.30 | 0.00 | 2.21 | 16 | 0 | 0.00 |
| `parts::delete_picks` | 6 | 3.46 | 0.02 | 3.43 | 0.00 | 3.45 | 11 | 0 | 0.00 |
| `measurement::tests` | 23 | 3.46 | 2.17 | 1.28 | 0.00 | 1.06 | 41 | 1 | 0.00 |
| `sketch_copies::panel_tests` | 10 | 2.52 | 2.52 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `state::tests` | 12 | 2.24 | 0.08 | 2.16 | 0.00 | 2.17 | 19 | 0 | 0.00 |
| `sketch_tools::typed_click_tests` | 13 | 2.18 | 2.18 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `export::step` | 3 | 2.05 | 1.18 | 0.86 | 0.00 | 0.68 | 27 | 0 | 0.00 |
| `parts::replacements` | 2 | 1.62 | 0.15 | 1.47 | 0.00 | 1.48 | 2 | 0 | 0.00 |
| `parts` | 8 | 1.49 | 0.29 | 1.21 | 0.00 | 1.21 | 11 | 0 | 0.00 |
| `sketch_tools::relations::close_tests::trade_tests` | 5 | 1.46 | 1.46 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `sketch_ui::picking::tests` | 10 | 1.44 | 1.44 | 0.00 | 0.00 | 0.00 | 1 | 0 | 0.00 |
| `visit::tests::repairs` | 4 | 1.39 | 1.27 | 0.12 | 0.00 | 0.08 | 23 | 0 | 0.00 |
| `visit::tests::field_returns` | 1 | 1.38 | 1.32 | 0.06 | 0.00 | 0.06 | 2 | 0 | 0.00 |
| `sketch_tools::on_curve::tests` | 4 | 1.26 | 0.46 | 0.80 | 0.00 | 0.80 | 16 | 0 | 0.00 |
| `replies::tests` | 5 | 1.22 | 0.58 | 0.64 | 0.01 | 0.50 | 17 | 0 | 0.00 |
| `sections::tests` | 15 | 1.19 | 0.51 | 0.68 | 0.00 | 0.68 | 24 | 0 | 0.00 |
| `file_commands::tests` | 21 | 1.19 | 1.13 | 0.06 | 0.10 | 0.00 | 2 | 0 | 0.00 |
| `visit::tests::question_escape` | 1 | 1.14 | 1.14 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `dimensions::tests` | 73 | 1.08 | 0.95 | 0.13 | 0.00 | 0.13 | 9 | 0 | 0.00 |
| `finish::face_sketch::tests` | 11 | 0.88 | 0.57 | 0.31 | 0.00 | 0.30 | 34 | 0 | 0.00 |
| `finish::face_sketch` | 2 | 0.78 | 0.02 | 0.76 | 0.00 | 0.77 | 14 | 0 | 0.00 |
| `visit::tests::receipts` | 3 | 0.69 | 0.69 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `sketch_tools::held_tests` | 4 | 0.63 | 0.63 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `sections::draft_tests` | 4 | 0.61 | 0.09 | 0.52 | 0.00 | 0.53 | 6 | 0 | 0.00 |
| `tests::temp_places` | 7 | 0.60 | 0.60 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `revolve_axis::tests` | 6 | 0.59 | 0.09 | 0.50 | 0.00 | 0.50 | 9 | 0 | 0.00 |
| `features::revolve_cut_tests` | 4 | 0.59 | 0.01 | 0.58 | 0.00 | 0.57 | 12 | 0 | 0.00 |
| `commands::tests` | 9 | 0.57 | 0.45 | 0.12 | 0.00 | 0.06 | 4 | 0 | 0.00 |
| `fields::tests::panels` | 9 | 0.56 | 0.48 | 0.08 | 0.00 | 0.07 | 7 | 0 | 0.00 |
| `sketch_tools::demo_tests` | 4 | 0.54 | 0.02 | 0.52 | 0.00 | 0.52 | 11 | 0 | 0.00 |
| `features::tests` | 16 | 0.54 | 0.06 | 0.48 | 0.00 | 0.46 | 27 | 0 | 0.00 |
| `sketch_tools::view_change_tests` | 2 | 0.50 | 0.50 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `picks::tests` | 7 | 0.45 | 0.44 | 0.01 | 0.00 | 0.00 | 2 | 0 | 0.00 |
| `export::revision_tests` | 6 | 0.41 | 0.38 | 0.04 | 0.01 | 0.03 | 13 | 0 | 0.00 |
| `part_sketch::tests` | 13 | 0.39 | 0.02 | 0.37 | 0.00 | 0.38 | 51 | 0 | 0.00 |
| `sketch_tools::habit_tests` | 4 | 0.39 | 0.33 | 0.05 | 0.00 | 0.05 | 2 | 0 | 0.00 |
| `export::step::tests` | 2 | 0.39 | 0.22 | 0.16 | 0.01 | 0.07 | 6 | 0 | 0.00 |
| `actions::tests` | 5 | 0.37 | 0.36 | 0.02 | 0.00 | 0.01 | 4 | 0 | 0.00 |
| `visit::tests::operands` | 2 | 0.35 | 0.34 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `tests::window` | 5 | 0.34 | 0.34 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `replacement::tests` | 4 | 0.34 | 0.32 | 0.02 | 0.00 | 0.02 | 6 | 0 | 0.00 |
| `features::drawn_axis_tests` | 2 | 0.30 | 0.16 | 0.14 | 0.00 | 0.14 | 4 | 0 | 0.00 |
| `mass_properties::tests` | 5 | 0.29 | 0.27 | 0.01 | 0.00 | 0.01 | 6 | 0 | 0.00 |
| `tests::clocks` | 2 | 0.26 | 0.26 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `sketch_tools::path_tests` | 13 | 0.26 | 0.26 | 0.00 | 0.02 | 0.00 | 0 | 0 | 0.00 |
| `inspect_view::tests` | 10 | 0.24 | 0.23 | 0.01 | 0.00 | 0.01 | 5 | 0 | 0.00 |
| `import` | 2 | 0.24 | 0.23 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `replacement` | 3 | 0.23 | 0.23 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `field_choices::tests` | 7 | 0.22 | 0.22 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `planes::tests` | 4 | 0.21 | 0.20 | 0.02 | 0.00 | 0.02 | 7 | 0 | 0.00 |
| `tests` | 1 | 0.21 | 0.19 | 0.03 | 0.05 | 0.00 | 0 | 0 | 0.00 |
| `parts::tests` | 6 | 0.21 | 0.15 | 0.06 | 0.00 | 0.06 | 10 | 0 | 0.00 |
| `features` | 6 | 0.20 | 0.11 | 0.10 | 0.00 | 0.09 | 3 | 0 | 0.00 |
| `finish::hole_points::tests` | 6 | 0.16 | 0.15 | 0.01 | 0.00 | 0.01 | 6 | 0 | 0.00 |
| `finish::edge_hole::tests` | 3 | 0.16 | 0.15 | 0.00 | 0.00 | 0.00 | 2 | 0 | 0.00 |
| `tree_menu::tests` | 5 | 0.14 | 0.14 | 0.00 | 0.00 | 0.00 | 2 | 0 | 0.00 |
| `commands::picking::tests::pairs` | 1 | 0.14 | 0.08 | 0.06 | 0.00 | 0.06 | 2 | 0 | 0.00 |
| `state::selection::panel::tests` | 1 | 0.14 | 0.01 | 0.13 | 0.00 | 0.10 | 28 | 0 | 0.00 |
| `rotate` | 1 | 0.13 | 0.08 | 0.05 | 0.00 | 0.05 | 2 | 0 | 0.00 |
| `deferred_input` | 2 | 0.11 | 0.11 | 0.00 | 0.00 | 0.00 | 1 | 0 | 0.00 |
| `planes` | 1 | 0.10 | 0.06 | 0.04 | 0.00 | 0.04 | 1 | 0 | 0.00 |
| `sketch_tools::next_tests` | 13 | 0.10 | 0.10 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `sketch_trim::tests` | 2 | 0.09 | 0.01 | 0.08 | 0.00 | 0.08 | 30 | 0 | 0.00 |
| `import::tests` | 1 | 0.08 | 0.08 | 0.00 | 0.01 | 0.00 | 0 | 0 | 0.00 |
| `inspect_view` | 1 | 0.06 | 0.06 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `recovery::tests` | 10 | 0.06 | 0.03 | 0.03 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `tests::seam` | 4 | 0.05 | 0.05 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `sketch_tools::square_tests` | 12 | 0.04 | 0.04 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `tests::sources` | 2 | 0.04 | 0.04 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `disk::open_tests` | 6 | 0.03 | 0.01 | 0.01 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `recent::tests` | 7 | 0.03 | 0.02 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `sketch_tools::relations::placement_tests` | 5 | 0.01 | 0.01 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `disk::tests` | 2 | 0.01 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `tests::demo_lines` | 2 | 0.01 | 0.01 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `sketch_tools::relations` | 2 | 0.01 | 0.01 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `sketch_tools::typed_line_tests` | 10 | 0.01 | 0.01 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `fields::tests` | 8 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `fields::tests::dimensions_from_geometry` | 6 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 1 | 0 | 0.00 |
| `sketch_tools::shape_tests` | 2 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `commands::repair::tests` | 1 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `sketch_tools::relations::tests` | 5 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `dimensions::display` | 3 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `sketch_copies::tests` | 4 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `sketch_tools::relations::trade_component::tests` | 2 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `sketch_tools::tests` | 11 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `tests::sources::selection_fields::access::attempts` | 6 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `extrusion_ends::tests` | 2 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `feature_dimensions::tests` | 4 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `sketch_tools::arc_tests` | 3 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `sketch_tools::loose_and_slot_tests` | 2 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `commands::picking::hole_first` | 1 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `dimensions::display::guides::tests` | 5 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `sketch_tools::key_order_tests` | 2 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `field_number::tests` | 4 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `state::selection::words::tests` | 1 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `measurement::geometry::tests` | 1 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `object_list` | 1 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `dimensions::display::guides` | 1 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| `finish::radial_hole::tests` | 1 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 0 | 0.00 |
| Total | 1130 | 30,260.88 | 14,662.06 | 15,598.82 | 12,531.22 | 13,656.09 | 408730 | 360765 | 11,489.68 |

## Settled document grid

The 13 starting documents each ran 22 edits by three follow-ups. The grid made 858 starts and reported 568 applicable cells. A non-applicable combination also pays for its start. The other measured fixtures are named orders, counted separately from the grid. The meanings panel tables reported 132 held outcomes. Each count follows its own table’s existing definition.

| Grid test | Starts | Cells | Repeated start test CPU | Repeated start worker exact CPU | Combined |
| --- | ---: | ---: | ---: | ---: | ---: |
| `health_a_failing_part_beside_a_part_that_only_waits` | 66 | 31 | 245.14 | 227.12 | 472.26 |
| `health_a_failing_row_and_a_suppressed_row` | 66 | 61 | 94.18 | 23.96 | 118.14 |
| `health_a_failing_row_in_the_middle` | 66 | 52 | 262.60 | 290.73 | 553.33 |
| `health_five_failing_parts` | 66 | 49 | 1,026.30 | 917.28 | 1,943.59 |
| `health_one_part_nothing_failing` | 66 | 29 | 132.32 | 200.11 | 332.44 |
| `health_rolled_back_above_the_failure` | 66 | 31 | 268.44 | 278.81 | 547.25 |
| `health_rolled_back_below_the_failure` | 66 | 52 | 222.36 | 228.76 | 451.12 |
| `health_the_first_row_failing` | 66 | 25 | 143.69 | 189.43 | 333.13 |
| `health_the_last_row_failing` | 66 | 46 | 236.80 | 187.00 | 423.80 |
| `health_three_failing_parts` | 66 | 49 | 686.11 | 574.53 | 1,260.64 |
| `health_two_parts_failing_alike` | 66 | 61 | 676.74 | 601.31 | 1,278.05 |
| `health_twofail_as_saved` | 66 | 45 | 23.57 | 5.87 | 29.45 |
| `health_twofail_built` | 66 | 37 | 60.06 | 21.65 | 81.71 |

## Every main test

Sorted by name. CPU and calls belong to the single whole run except for the separate ignored section. The TSV files retain nanoseconds. Numbers in this table are rounded independently.

| Test | CPU s | Test s | Children s | Calls | No doc | OK | Repeat | Error repeat | Recipe repeat | Exact s | Repeat s | Poll s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `actions::tests::a_pick_tool_names_what_the_pointer_rests_on_and_says_select_other_once` | 0.073334 | 0.070533 | 0.002802 | 1 | 1 | 1 | 0 | 0 | 0 | 0.00298 | 0.00000 | 0.00000 |
| `actions::tests::a_view_click_without_topology_requires_the_tree_for_a_feature_but_can_delete_a_plain_body` | 0.071119 | 0.071119 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `actions::tests::a_viewport_click_reports_the_body_and_part_and_the_buttons_use_that_pick` | 0.090446 | 0.079893 | 0.010553 | 2 | 2 | 2 | 0 | 0 | 0 | 0.00460 | 0.00000 | 0.00000 |
| `actions::tests::drawing_and_editing_through_widget_actions_updates_the_tree_fields_and_sketch_mode` | 0.077222 | 0.074890 | 0.002332 | 1 | 1 | 1 | 0 | 0 | 0 | 0.00237 | 0.00000 | 0.00000 |
| `actions::tests::part_size_and_placement_ignore_field_actions_during_a_sketch_and_return_after_finish` | 0.060543 | 0.060543 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `combine::a_hidden_root_created_first_is_refined_after_the_visible_root` | 0.000043 | 0.000043 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `combine::a_refused_delete_names_the_consumer_and_an_available_way_out` | 0.000103 | 0.000103 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `combine::an_ordinary_diagnostic_is_not_read_as_a_feature_name` | 0.000049 | 0.000049 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `combine::combination_feedback_follows_the_built_result_after_a_tool_moves` | 1.200130 | 1.141056 | 0.059074 | 4 | 0 | 4 | 0 | 0 | 0 | 0.05589 | 0.00000 | 0.00000 |
| `combine::delete_protects_the_seed_and_splices_a_nested_row_then_releases_the_whole_body_mirror` | 0.000106 | 0.000106 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `combine::deleting_combinations_keeps_placed_inputs_and_a_mixed_refusal_is_atomic` | 0.000212 | 0.000212 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `combine::deleting_the_brackets_last_finish_keeps_its_stock_and_undo_restores_the_selection` | 0.000295 | 0.000295 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `combine::every_refusal_of_delete_and_remove_feature_says_first_what_was_not_done` | 0.000159 | 0.000159 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `combine::inspecting_nested_rows_adds_missing_measurements_without_replanning_the_displayed_parts` | 0.060075 | 0.059939 | 0.000136 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `combine::refreshing_the_selected_sketch_reuses_its_area_until_the_document_changes` | 0.000106 | 0.000106 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `combine::tests::a_feature_deep_in_a_part_is_placed_in_its_part_and_a_tool_in_its_cut` | 0.000054 | 0.000054 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `combine::tests::a_mirror_keeps_its_seed_row_and_its_moved_row_distinct_in_the_status` | 0.820839 | 0.005333 | 0.815506 | 6 | 6 | 6 | 0 | 0 | 1 | 0.81907 | 0.00000 | 0.00000 |
| `combine::tests::a_sketch_under_a_feature_is_placed_in_its_part_as_a_feature_is` | 0.000099 | 0.000099 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `combine::tests::an_empty_intersection_loses_its_mesh_and_undo_restores_its_row_and_measure` | 0.008320 | 0.000475 | 0.007845 | 3 | 3 | 2 | 0 | 0 | 1 | 0.00798 | 0.00000 | 0.00000 |
| `combine::tests::combining_needs_two_roots_and_keeps_the_first_pick_as_base` | 0.000056 | 0.000056 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `combine::tests::delete_counts_removed_requests_and_explains_each_refused_input` | 0.000049 | 0.000049 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `combine::tests::duplicate_refuses_loose_inputs_and_copies_only_the_selected_roots` | 0.000030 | 0.000030 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `combine::tests::inputs_mark_their_outermost_visible_root_and_only_selected_roots_get_handles` | 0.000024 | 0.000024 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `combine::tests::measure_reports_updating_while_a_previous_mesh_is_visible` | 0.032992 | 0.000635 | 0.032357 | 2 | 2 | 2 | 0 | 0 | 0 | 0.03264 | 0.00000 | 0.00000 |
| `combine::tests::n4_inspecting_a_legacy_hole_row_under_a_fillet_reports_its_completed_build` | 0.400523 | 0.004961 | 0.395562 | 6 | 6 | 6 | 0 | 0 | 1 | 0.39915 | 0.00000 | 0.00000 |
| `combine::tests::nested_combinations_have_their_own_measure_without_becoming_scene_bodies` | 0.004764 | 0.000268 | 0.004496 | 1 | 1 | 1 | 0 | 0 | 0 | 0.00456 | 0.00000 | 0.00000 |
| `combine::tests::nested_rows_follow_their_parent_in_base_first_order_at_each_depth` | 0.000044 | 0.000044 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `combine::tests::only_root_solids_are_submitted_and_only_input_placement_rebuilds_them` | 0.000036 | 0.000036 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `combine::tests::selecting_a_partly_cut_hole_row_names_its_omission_once` | 0.128999 | 0.005995 | 0.123003 | 28 | 28 | 28 | 0 | 0 | 20 | 0.09544 | 0.00000 | 0.00000 |
| `combine::tests::shallow_nested_measures_stay_eager_in_a_large_document` | 0.002874 | 0.002874 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `combine::tests::the_selected_mirror_numbers_every_omitted_drill_in_its_seed_row` | 9.261807 | 0.179652 | 9.082155 | 22 | 22 | 22 | 0 | 0 | 7 | 8.90469 | 0.00000 | 0.00000 |
| `combine::the_settled_history_reports_the_missing_hole_and_each_later_features_own_result` | 3.092432 | 1.636140 | 1.456292 | 10 | 0 | 5 | 0 | 0 | 2 | 1.45326 | 0.00000 | 0.00000 |
| `combine::the_status_never_says_failed_while_the_rows_are_being_checked` | 3.763260 | 2.296467 | 1.466793 | 23 | 0 | 12 | 8 | 0 | 11 | 1.46180 | 0.00858 | 0.00000 |
| `combine::the_waiting_count_matches_tree_rows_and_excludes_failures_in_untouched_parts` | 0.000115 | 0.000115 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `combine::whole_part_history_from_a_nested_row_gives_the_root_and_count_in_both_directions` | 0.000067 | 0.000067 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `commands::picking::hole_first::hole_pressed_first_asks_for_the_face_whatever_body_is_selected` | 0.000059 | 0.000059 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `commands::picking::tests::a_feature_tool_left_for_a_sketch_drops_its_picks` | 0.122279 | 0.061051 | 0.061228 | 2 | 2 | 2 | 0 | 0 | 0 | 0.06175 | 0.00000 | 0.00000 |
| `commands::picking::tests::a_linear_direction_and_a_circular_axis_take_their_own_kind_of_edge` | 0.195762 | 0.059451 | 0.136311 | 2 | 2 | 2 | 0 | 0 | 0 | 0.13473 | 0.00000 | 0.00000 |
| `commands::picking::tests::a_refused_pick_then_delete_deletes_nothing_in_every_tool` | 0.122393 | 0.062473 | 0.059920 | 2 | 2 | 2 | 0 | 0 | 2 | 0.06043 | 0.00000 | 0.00000 |
| `commands::picking::tests::a_second_press_leaves_a_staged_feature_and_cannot_cancel_its_build` | 0.065854 | 0.061433 | 0.004421 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00251 | 0.00000 | 0.00000 |
| `commands::picking::tests::command_first_circular_pattern_uses_the_typed_sweep_and_count` | 0.059535 | 0.059142 | 0.000393 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `commands::picking::tests::command_first_cut_preserves_both_row_picks_and_commits_the_typed_depth` | 0.062466 | 0.060186 | 0.002280 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `commands::picking::tests::command_first_fillet_collects_edges_without_shift_and_uses_the_radius_in_its_job` | 0.065653 | 0.060177 | 0.005476 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00242 | 0.00000 | 0.00000 |
| `commands::picking::tests::command_first_forms_open_for_each_supported_feature_and_escape_keeps_the_document` | 0.057696 | 0.057696 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `commands::picking::tests::command_first_mirror_replaces_the_seed_face_with_the_next_flat_face` | 0.058623 | 0.056048 | 0.002574 | 2 | 2 | 2 | 0 | 0 | 1 | 0.00226 | 0.00000 | 0.00000 |
| `commands::picking::tests::command_first_rib_takes_the_open_sketch_and_uses_the_entered_thickness` | 0.057992 | 0.057503 | 0.000489 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `commands::picking::tests::command_first_shell_uses_its_thickness_after_picking_two_openings` | 0.070270 | 0.061498 | 0.008773 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00222 | 0.00000 | 0.00000 |
| `commands::picking::tests::fillet_and_chamfer_act_at_once_only_on_picked_edges` | 2.860313 | 1.272868 | 1.587445 | 20 | 20 | 20 | 0 | 0 | 18 | 1.11187 | 0.00000 | 0.00000 |
| `commands::picking::tests::fillet_or_chamfer_keeps_the_selected_faces_maker_in_properties` | 0.115781 | 0.060513 | 0.055268 | 1 | 1 | 1 | 0 | 0 | 0 | 0.05570 | 0.00000 | 0.00000 |
| `commands::picking::tests::hole_first_accepts_a_point_sketch_row_and_remains_ready_after_an_empty_sketch` | 0.057566 | 0.057414 | 0.000152 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `commands::picking::tests::hole_first_asks_which_part_to_drill_when_a_point_sketch_has_two_candidates` | 0.054305 | 0.054200 | 0.000105 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `commands::picking::tests::hole_first_drills_at_the_flat_face_click_and_a_second_press_during_build_waits` | 0.065160 | 0.059874 | 0.005286 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00234 | 0.00000 | 0.00000 |
| `commands::picking::tests::leaving_a_command_first_mirrors_wait_for_a_plane_drops_its_picks` | 0.115178 | 0.055304 | 0.059873 | 2 | 2 | 2 | 0 | 0 | 2 | 0.06044 | 0.00000 | 0.00000 |
| `commands::picking::tests::only_what_the_tool_made_in_this_visit_stays_selected_when_it_is_left` | 0.115173 | 0.055295 | 0.059878 | 2 | 2 | 2 | 0 | 0 | 2 | 0.05905 | 0.00000 | 0.00000 |
| `commands::picking::tests::pairs::a_command_pressed_in_another_tool_starts_with_nothing_picked_for_every_pair` | 0.139778 | 0.081116 | 0.058663 | 2 | 2 | 2 | 0 | 0 | 2 | 0.05919 | 0.00000 | 0.00000 |
| `commands::picking::tests::review_h_switching_with_a_pick_held_builds_nothing` | 0.115708 | 0.056214 | 0.059493 | 2 | 2 | 2 | 0 | 0 | 2 | 0.05999 | 0.00000 | 0.00000 |
| `commands::picking::tests::select_first_still_applies_at_once_after_a_tool_was_left` | 0.114375 | 0.054665 | 0.059710 | 2 | 2 | 2 | 0 | 0 | 2 | 0.05877 | 0.00000 | 0.00000 |
| `commands::picking::tests::the_same_part_clicked_twice_in_a_tool_leaves_the_picks_and_says_so` | 0.116535 | 0.056391 | 0.060144 | 2 | 2 | 2 | 0 | 0 | 2 | 0.06066 | 0.00000 | 0.00000 |
| `commands::repair::tests::a_new_pick_is_offered_only_for_a_lost_reference` | 0.003466 | 0.003466 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `commands::tests::an_intervening_key_disarms_every_unsaved_document_warning_even_during_a_face_pick` | 0.054120 | 0.054072 | 0.000048 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `commands::tests::an_unapplied_cut_reports_its_reason_while_a_pattern_is_pending` | 0.057267 | 0.057160 | 0.000107 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `commands::tests::cut_command_removes_material_from_a_translated_slanted_ledge` | 0.124138 | 0.059256 | 0.064881 | 4 | 4 | 4 | 0 | 0 | 1 | 0.06124 | 0.00000 | 0.00000 |
| `commands::tests::revolve_command_asks_between_two_centrelines_and_lists_first_the_one_the_profile_does_not_cross` | 0.106035 | 0.055100 | 0.050934 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `commands::tests::shortcuts_belong_to_the_document_only_outside_a_text_field` | 0.000017 | 0.000017 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `commands::tests::the_quit_accelerator_leaves_its_own_warning_armed_for_the_native_quit_request` | 0.053494 | 0.053439 | 0.000055 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `commands::tests::the_window_checks_id_capacity_before_one_or_two_item_edits` | 0.055506 | 0.055506 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `commands::tests::toolbar_buttons_dispatch_each_operation_and_report_why_a_command_cannot_run` | 0.058701 | 0.057754 | 0.000948 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `commands::tests::wheel_navigation_interrupts_a_discard_warning_before_the_next_new` | 0.055756 | 0.055690 | 0.000066 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `deferred_input::a_held_rebuild_keeps_its_part_when_an_earlier_pick_changes_properties` | 0.056977 | 0.054574 | 0.002403 | 1 | 0 | 0 | 0 | 0 | 0 | 0.00209 | 0.00000 | 0.00000 |
| `deferred_input::obsolete_row_focus_leaves_the_replayed_clicks_status_intact` | 0.053982 | 0.053982 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `delete_question::tests::a_feature_in_a_rolled_back_part_asks_the_same_and_the_rollback_ends_with_its_row` | 0.054769 | 0.054629 | 0.000140 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `delete_question::tests::cancel_escape_or_another_command_while_asked_deletes_nothing` | 0.055716 | 0.055602 | 0.000115 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `delete_question::tests::delete_asks_in_a_bar_and_yes_removes_every_named_row_in_one_undo_step` | 0.055568 | 0.055416 | 0.000152 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `delete_question::tests::delete_only_the_selected_row_leaves_what_names_its_faces_to_fail` | 0.054081 | 0.053949 | 0.000132 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `delete_question::tests::delete_with_nothing_built_on_it_does_not_ask` | 0.054521 | 0.054521 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `delete_question::tests::the_bushings_fillet_goes_alone_and_its_receipt_stays_when_the_part_is_built_again` | 72.953888 | 27.061584 | 45.892304 | 141 | 0 | 141 | 36 | 0 | 103 | 45.52677 | 0.02234 | 0.00000 |
| `delete_question::tests::the_question_marks_every_feature_for_a_selected_heading_and_cancel_keeps_the_file` | 0.055087 | 0.054981 | 0.000106 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimension_edit::tests::a_queued_whole_field_replacement_follows_the_pick_and_uses_the_new_field_width` | 0.073870 | 0.067908 | 0.005962 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimension_edit::tests::a_replayed_face_sketch_finishes_before_the_next_save` | 0.104688 | 0.093684 | 0.011004 | 1 | 1 | 1 | 0 | 0 | 0 | 0.00229 | 0.00000 | 0.00343 |
| `dimension_edit::tests::an_uncommitted_second_dimension_survives_the_first_workers_answer` | 0.073666 | 0.067598 | 0.006068 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimension_edit::tests::an_unrelated_body_arrives_while_the_queue_waits_for_a_second_solve` | 0.073856 | 0.067585 | 0.006271 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimension_edit::tests::another_dimension_and_undo_keep_their_positions_in_the_queue` | 0.280117 | 0.261587 | 0.018530 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimension_edit::tests::committing_a_large_dimension_holds_the_old_sketch_and_publishes_one_edit` | 0.063743 | 0.060824 | 0.002919 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimension_edit::tests::delete_or_finish_then_save_and_quit_replay_even_if_the_worker_is_gone` | 0.378107 | 0.350248 | 0.027859 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.01164 |
| `dimension_edit::tests::escape_clears_the_solved_sketch_highlights_and_a_refusal_keeps_the_next_value` | 0.459572 | 0.357308 | 0.102264 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimension_edit::tests::one_turn_replays_150_keys_and_starts_the_save` | 0.102309 | 0.093726 | 0.008583 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.02283 |
| `dimension_edit::tests::queued_backspace_and_return_finish_only_the_remaining_path` | 0.077668 | 0.070324 | 0.007344 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimension_edit::tests::queued_extrude_finishes_the_sketch_after_the_pending_size_is_committed` | 0.068694 | 0.065657 | 0.003037 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimension_edit::tests::saves_on_either_side_of_a_queued_edit_write_their_own_revisions` | 0.130638 | 0.115793 | 0.014846 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.02065 |
| `dimension_edit::tests::selection_of_large_sketches_does_not_inspect_or_tessellate_on_the_window_thread` | 50.962264 | 50.390588 | 0.571677 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimension_edit::tests::two_values_in_the_same_field_are_two_edits_even_with_a_held_worker` | 0.131030 | 0.121808 | 0.009222 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimension_edit::tests::worker_dimension_arms_the_window_frame_trace` | 0.070908 | 0.067838 | 0.003070 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::display::a_negative_right_angle_spans_one_clockwise_quadrant_and_a_reflex_angle_spans_three` | 0.000029 | 0.000029 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::display::angle_guides_start_at_the_retained_corner_in_both_pick_orders` | 0.000030 | 0.000030 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::display::guides::multiple_directed_turns_share_the_same_circle_and_finish_at_the_stored_angle` | 0.000015 | 0.000015 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::display::guides::tests::a_distance_through_its_old_label_offset_has_two_nonzero_witnesses_and_parallel_strokes` | 0.000009 | 0.000009 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::display::guides::tests::an_angle_arc_meets_both_rays_and_the_arrows_follow_the_arc` | 0.000018 | 0.000018 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::display::guides::tests::the_arc_for_two_separate_directed_lines_can_show_a_reflex_turn` | 0.000008 | 0.000008 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::display::guides::tests::the_length_witnesses_start_at_the_measured_points_and_arrows_end_at_the_dimension_line` | 0.000008 | 0.000008 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::display::guides::tests::the_radius_leader_and_its_arrow_meet_at_the_arc` | 0.000007 | 0.000007 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::display::three_hundred_angle_guides_share_one_set_of_corner_directions` | 0.001606 | 0.001606 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::a_boss_selects_its_depth_and_a_cut_names_the_extrusion_while_keeping_its_measurement` | 0.001529 | 0.000242 | 0.001287 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::a_circle_with_a_fixed_centre_stays_blue_until_its_radius_is_dimensioned` | 0.000112 | 0.000112 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::a_dimension_value_uses_angle_or_length_units_based_on_the_dimension` | 0.000212 | 0.000212 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::a_fillet_radius_label_leaves_its_construction_corner_free_to_pick` | 0.000113 | 0.000113 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::a_free_point_and_a_line_picked_together_go_in_one_delete_and_come_back_in_one_undo` | 0.000088 | 0.000088 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::a_label_removed_before_its_click_arrives_preserves_the_current_sketch_pick` | 0.000038 | 0.000038 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::a_multi_line_relation_is_one_undo_step_and_a_conflicting_batch_leaves_no_trace` | 0.000441 | 0.000441 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::a_point_to_line_dimension_names_the_point_and_actual_line_in_the_panel` | 0.000130 | 0.000130 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::a_refused_dimension_keeps_the_point_its_fields_and_the_size_entry` | 0.054090 | 0.054090 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::a_refused_extrude_cut_keeps_both_picks_and_the_document` | 0.000095 | 0.000095 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::a_retraced_outline_in_an_older_file_also_explains_why_extrude_will_refuse_it` | 0.000070 | 0.000070 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::a_row_direction_can_be_picked_where_a_ring_guide_doubles_back_over_it` | 0.000012 | 0.000012 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::a_short_side_still_has_a_middle_and_corner_picks_at_each_zoom` | 0.000012 | 0.000012 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::an_arc_radius_uses_its_center_and_point_on_arc_reports_the_document_refusal` | 0.001151 | 0.001151 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::an_axis_centreline_has_its_own_construction_style_and_is_pickable` | 0.000034 | 0.000034 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::an_axis_dimension_uses_the_label_side_and_offers_radius_or_diameter` | 0.000152 | 0.000152 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::an_empty_sketch_has_its_own_state_and_a_shared_corner_displays_its_inside_angle` | 0.000065 | 0.000065 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::an_overall_plate_dimension_and_a_shared_radius_work_in_either_order` | 0.008301 | 0.008301 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::crossing_or_touching_outlines_explain_the_extrude_refusal_in_properties_and_on_finish` | 0.000172 | 0.000172 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::deleting_a_selected_relation_dimension_or_curves_preserves_other_outlines_and_undo` | 0.000164 | 0.000164 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::deleting_the_height_row_then_dragging_point_three_updates_the_plate` | 0.084363 | 0.057697 | 0.026666 | 1 | 1 | 1 | 0 | 0 | 0 | 0.02555 | 0.00000 | 0.00000 |
| `dimensions::tests::dimension_labels_follow_the_length_radius_angle_and_distances_in_the_placed_plane` | 0.000885 | 0.000885 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::dimension_picks_the_origin_without_allocating_it_until_the_dimension_commits` | 0.000113 | 0.000113 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::dimension_with_an_empty_selection_stops_the_drawing_tool` | 0.053114 | 0.053114 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::dragging_a_tangent_circle_through_a_fixed_line_names_the_circle_that_would_collapse` | 0.000306 | 0.000306 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::each_dimension_starts_at_the_existing_measurement_and_selects_its_value` | 0.000496 | 0.000496 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::each_driving_dimension_adds_witnesses_or_arrowheads_without_adding_pickable_labels` | 0.003189 | 0.003189 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::each_relation_checks_its_operands_and_reports_what_the_button_needs` | 0.000052 | 0.000052 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::escape_cancels_the_gesture_then_clears_picks_then_returns_to_pick_and_keeps_editing` | 0.053447 | 0.053447 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::escape_during_a_point_drag_is_delivered_to_the_view` | 0.052455 | 0.052455 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::every_relation_has_an_ascii_mark_and_marks_on_one_curve_share_an_ordered_row` | 0.000817 | 0.000817 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::extrude_and_body_tools_explain_the_required_selection_in_plain_words` | 0.000020 | 0.000020 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::finishing_a_sketch_with_only_loose_geometry_preserves_its_points_and_dimensions` | 0.000068 | 0.000068 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::fixing_several_points_skips_the_fixed_origin_and_undo_restores_the_free_corner` | 0.000135 | 0.000135 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::foreign_snaps_fixed_points_and_escape_restorations_leave_history_untouched` | 0.000197 | 0.000197 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::four_picked_corners_share_one_driving_radius_and_refusal_keeps_the_picks` | 0.000789 | 0.000789 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::geometry_wins_over_a_label_and_the_label_can_be_selected_directly` | 0.000088 | 0.000088 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::live_point_dragging_changes_only_the_preview_and_release_is_one_undo_step` | 0.000135 | 0.000135 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::loose_lines_are_guides_idle_and_editing_and_take_the_pick_colour_when_selected` | 0.053271 | 0.053271 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::marks_start_checked_and_can_be_hidden_without_removing_panel_relations` | 0.051979 | 0.051979 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::only_the_current_sketch_tool_is_highlighted_while_editing` | 0.054875 | 0.054875 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::opening_a_loft_section_deletes_the_selected_relation_in_the_same_step` | 0.000222 | 0.000222 | 0.000000 | 1 | 1 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::picking_a_centreline_can_dimension_it_and_delete_it_together_with_a_second_line` | 0.000209 | 0.000209 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::picking_an_oblique_circle_uses_eight_layout_points_for_the_curve_and_three_for_its_centre` | 0.000020 | 0.000020 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::points_win_over_curves_inside_reach_and_shift_toggles_geometry_and_labels` | 0.000028 | 0.000028 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::pressing_each_relation_button_checks_the_selection_then_commits_the_named_relation` | 0.058113 | 0.058113 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::removing_sketch_picks_names_the_dimension_outline_or_relations` | 0.000151 | 0.000151 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::repeated_relations_keep_distinct_button_names_in_the_panel` | 0.000066 | 0.000066 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::returning_the_value_field_commits_or_restores_the_document_value_and_reports_freedom` | 0.054276 | 0.054276 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::retyping_the_outline_of_a_fixed_circle_explains_why_its_center_stayed` | 0.000192 | 0.000192 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::sketch_fillet_preserves_the_pick_and_document_on_a_bad_radius_even_at_a_held_corner` | 0.000072 | 0.000072 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::sketch_fillet_uses_size_or_one_fifth_of_the_shorter_side_and_selects_the_radius` | 0.000260 | 0.000260 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::sketch_fillet_with_no_picks_switches_to_picking_corners` | 0.000012 | 0.000012 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::snap_targets_follow_the_preview_and_keep_sketch_point_indices_ahead_of_face_targets` | 0.000097 | 0.000097 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::solved_points_and_curves_get_defined_active_and_picked_ink_without_losing_the_fill` | 0.000081 | 0.000081 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::switching_to_move_rotate_or_measure_keeps_the_selected_face_and_edge` | 0.052381 | 0.052381 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::tangent_with_a_point_first_holds_the_tangency_at_that_point` | 0.000087 | 0.000087 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::the_arc_button_and_shortcut_can_switch_tools_during_a_sketch_point_press` | 0.106829 | 0.106829 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::the_bare_extrude_keeps_its_mesh_while_the_profile_is_open_and_undo_rebuilds_it` | 0.003110 | 0.000481 | 0.002629 | 3 | 3 | 2 | 0 | 0 | 1 | 0.00280 | 0.00000 | 0.00000 |
| `dimensions::tests::the_coordinate_fields_move_free_points_and_report_constrained_coordinates` | 0.000180 | 0.000180 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::the_dimension_tool_pairs_points_and_parallel_lines_and_stays_active` | 0.000173 | 0.000173 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::the_dimensioned_plate_rebuilds_around_its_positioned_hole_and_refuses_a_second_width` | 0.107487 | 0.005622 | 0.101865 | 4 | 4 | 4 | 0 | 0 | 1 | 0.10319 | 0.00000 | 0.00000 |
| `dimensions::tests::the_next_fillet_uses_the_last_edited_radius_until_size_overrides_it_or_the_session_ends` | 0.000538 | 0.000538 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::the_origin_wins_over_a_crossing_line_and_can_be_its_midpoint` | 0.000086 | 0.000086 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::the_panel_names_picks_lists_relations_and_shows_only_their_editable_fields` | 0.000117 | 0.000117 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::the_properties_panel_scrolls_to_the_end_of_a_long_constraint_list` | 0.057085 | 0.055737 | 0.001348 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::the_section_commands_explain_shift_click_and_an_implied_relation_says_so` | 0.000141 | 0.000141 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::the_sketch_axes_take_relations_and_keep_their_fixed_coordinates` | 0.000366 | 0.000366 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::the_sketch_tool_buttons_dispatch_by_their_exact_names_and_a_keeps_the_line_chain` | 0.053765 | 0.053765 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::the_sketch_toolbar_rows_panel_buttons_and_finish_status_drive_the_real_commands` | 0.052242 | 0.052242 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::two_point_alignment_can_use_the_fixed_sketch_origin` | 0.000100 | 0.000100 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::two_retained_corners_dimension_the_width_after_rounding` | 0.002962 | 0.002962 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `dimensions::tests::widget_drag_actions_show_the_solved_pose_and_fixed_point_feedback_before_release` | 0.053194 | 0.053194 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `disk::open_tests::a_lease_keeps_the_unlinked_inode_allocated_until_release` | 0.001564 | 0.001564 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `disk::open_tests::approved_copies_keep_the_warning_alive_across_atomic_save_and_symlink_open` | 0.002717 | 0.002717 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `disk::open_tests::independent_test_processes_can_claim_the_same_document` | 0.002721 | 0.002721 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `disk::open_tests::releasing_a_document_during_another_threads_fork_releases_both_leases` | 0.016073 | 0.002393 | 0.013680 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `disk::open_tests::simultaneous_first_opens_allow_one_copy_and_warn_the_other` | 0.002072 | 0.001255 | 0.000817 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `disk::open_tests::the_os_releases_an_open_document_when_a_process_exits_without_dropping_it` | 0.002451 | 0.002451 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `disk::tests::an_external_replacement_at_the_exchange_is_restored` | 0.001953 | 0.001953 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `disk::tests::simultaneous_saves_have_one_complete_winner` | 0.004926 | 0.001401 | 0.003526 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `disk::window_tests::a_hard_link_warns_for_the_current_file_and_releases_the_displaced_inode` | 0.126696 | 0.124783 | 0.001913 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00831 |
| `disk::window_tests::a_second_disk_change_needs_a_fresh_overwrite_and_failed_reload_keeps_edits` | 0.073915 | 0.071587 | 0.002329 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.01548 |
| `disk::window_tests::changed_file_offers_overwrite_another_name_or_confirmed_reload` | 0.182284 | 0.178953 | 0.003331 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.01725 |
| `disk::window_tests::creating_a_dangling_links_target_keeps_its_real_path_leased` | 0.128468 | 0.126098 | 0.002371 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.01598 |
| `disk::window_tests::open_anyway_does_not_approve_another_held_target_after_a_link_moves` | 0.058426 | 0.057793 | 0.000633 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00095 |
| `disk::window_tests::overwrite_and_save_copy_include_the_property_still_being_edited` | 0.126269 | 0.123925 | 0.002344 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.01563 |
| `disk::window_tests::registry_failure_allows_open_save_as_and_save_and_warns_once` | 4.293977 | 4.279826 | 0.014151 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 4.04469 |
| `disk::window_tests::save_anyway_keeps_a_later_edit_to_the_held_destination` | 0.059274 | 0.058611 | 0.000663 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00501 |
| `disk::window_tests::save_as_offers_cancel_and_save_anyway_for_a_held_destination` | 0.063703 | 0.062370 | 0.001333 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00651 |
| `disk::window_tests::save_goes_on_without_the_lease_while_another_process_holds_the_gate` | 2.008271 | 2.004526 | 0.003745 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 1.94988 |
| `edge_edit::tests::a_click_acts_only_on_what_the_build_answers_for_every_drawing_and_click` | 2.472532 | 1.156059 | 1.316473 | 152 | 152 | 152 | 0 | 0 | 143 | 1.30946 | 0.00000 | 0.00000 |
| `edge_edit::tests::a_click_before_finishs_answer_waits_and_is_an_ordinary_click` | 0.065108 | 0.056397 | 0.008712 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00373 | 0.00000 | 0.00000 |
| `edge_edit::tests::a_failed_chamfer_says_in_edges_only_the_length_and_a_built_one_that_it_is_bevelled` | 0.424571 | 0.116263 | 0.308308 | 10 | 9 | 8 | 0 | 0 | 3 | 0.31016 | 0.00000 | 0.00000 |
| `edge_edit::tests::a_failed_fillet_says_in_edges_only_the_length_of_its_edge` | 0.096042 | 0.054825 | 0.041217 | 4 | 3 | 2 | 0 | 0 | 0 | 0.04040 | 0.00000 | 0.00000 |
| `edge_edit::tests::a_finish_on_every_edge_shows_every_edge_and_taking_one_away_keeps_the_others` | 9.582698 | 3.830395 | 5.752304 | 16 | 12 | 16 | 0 | 0 | 8 | 5.64802 | 0.00000 | 0.00000 |
| `edge_edit::tests::a_genuine_loss_is_said_only_where_the_build_fails_for_it` | 0.585136 | 0.258357 | 0.326779 | 13 | 13 | 13 | 0 | 0 | 11 | 0.33034 | 0.00000 | 0.00000 |
| `edge_edit::tests::a_kept_edge_is_stored_as_it_is_now_when_the_fillet_cannot_be_built` | 0.111813 | 0.072643 | 0.039170 | 3 | 3 | 2 | 0 | 0 | 1 | 0.03733 | 0.00000 | 0.00000 |
| `edge_edit::tests::a_lost_edge_is_shown_as_lost_kept_as_stored_and_taken_out_only_by_name` | 2.164403 | 1.837484 | 0.326919 | 58 | 16 | 58 | 18 | 0 | 41 | 0.31826 | 0.00031 | 0.00000 |
| `edge_edit::tests::a_rim_whose_hole_is_gone_stays_in_the_set_when_an_edge_is_added` | 0.614893 | 0.535504 | 0.079390 | 13 | 3 | 13 | 5 | 0 | 10 | 0.07833 | 0.00004 | 0.00000 |
| `edge_edit::tests::a_rolled_back_or_suppressed_fillet_says_in_one_sentence_how_to_change_its_edges` | 0.054043 | 0.052213 | 0.001829 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00186 | 0.00000 | 0.00000 |
| `edge_edit::tests::an_answer_the_document_refuses_ends_edges_and_the_window_answers` | 0.061180 | 0.053882 | 0.007298 | 3 | 3 | 3 | 0 | 0 | 3 | 0.00421 | 0.00000 | 0.00000 |
| `edge_edit::tests::changed_edges_follow_repeats_rims_and_a_resized_part` | 8.192333 | 3.553011 | 4.639322 | 61 | 45 | 61 | 0 | 0 | 35 | 4.58495 | 0.00000 | 0.00000 |
| `edge_edit::tests::edges_chosen_then_the_part_resized_before_finish_follow_the_part` | 0.438148 | 0.344414 | 0.093734 | 8 | 6 | 8 | 0 | 0 | 4 | 0.09014 | 0.00000 | 0.00000 |
| `edge_edit::tests::edges_counts_each_kind_of_unheld_end_by_edge` | 0.946751 | 0.173698 | 0.773053 | 12 | 12 | 12 | 0 | 0 | 2 | 0.77817 | 0.00000 | 0.00000 |
| `edge_edit::tests::edges_finish_answered_without_names_keeps_the_untouched_name` | 0.086963 | 0.056397 | 0.030566 | 6 | 6 | 6 | 0 | 0 | 3 | 0.03141 | 0.00000 | 0.00000 |
| `edge_edit::tests::edges_lights_the_fillets_edge_and_a_click_adds_or_takes_one_away_but_not_the_last` | 0.053993 | 0.052264 | 0.001729 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00176 | 0.00000 | 0.00000 |
| `edge_edit::tests::edges_names_the_edge_under_the_pointer` | 0.053831 | 0.051798 | 0.002033 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00216 | 0.00000 | 0.00000 |
| `edge_edit::tests::edges_stands_on_the_body_the_build_gives_the_feature` | 0.322739 | 0.108751 | 0.213987 | 32 | 23 | 24 | 2 | 0 | 18 | 0.21349 | 0.00002 | 0.00000 |
| `edge_edit::tests::escape_cancel_or_another_command_keeps_the_feature_as_it_was` | 0.063398 | 0.054905 | 0.008493 | 5 | 5 | 5 | 0 | 0 | 5 | 0.00858 | 0.00000 | 0.00000 |
| `edge_edit::tests::finish_applies_the_new_set_as_one_edit_that_one_undo_takes_back` | 0.433886 | 0.355343 | 0.078544 | 4 | 2 | 4 | 0 | 0 | 3 | 0.07277 | 0.00000 | 0.00000 |
| `edge_edit::tests::finish_applies_what_was_chosen_when_the_exact_body_replaces_the_preview` | 0.660956 | 0.572294 | 0.088662 | 12 | 8 | 12 | 0 | 0 | 8 | 0.08585 | 0.00000 | 0.00000 |
| `edge_edit::tests::lost_is_said_on_the_exact_bodys_answer_and_a_commit_keeps_the_untouched_name` | 1.055021 | 0.561548 | 0.493473 | 79 | 79 | 79 | 0 | 0 | 73 | 0.49394 | 0.00000 | 0.00000 |
| `edge_edit::tests::one_edges_session_keeps_an_edge_that_ends_elsewhere_as_it_is_now` | 1.393143 | 0.781637 | 0.611506 | 32 | 20 | 32 | 6 | 0 | 23 | 0.60378 | 0.14562 | 0.00000 |
| `edge_edit::tests::return_in_edges_keeps_an_edge_whose_end_face_is_gone_as_it_is_now` | 1.802934 | 0.712019 | 1.090915 | 15 | 10 | 15 | 0 | 0 | 4 | 1.08712 | 0.00000 | 0.00000 |
| `edge_edit::tests::the_clamps_chamfer_on_two_interrupted_rims_shows_two_edges_none_lost` | 3.365745 | 0.132085 | 3.233660 | 97 | 97 | 97 | 0 | 0 | 78 | 3.26726 | 0.00000 | 0.00000 |
| `edge_edit::tests::the_status_counts_every_edge_or_names_a_lost_one_when_the_body_arrives` | 0.123118 | 0.056592 | 0.066526 | 3 | 3 | 3 | 0 | 0 | 2 | 0.06717 | 0.00000 | 0.00000 |
| `edge_edit::tests::two_stored_picks_found_as_one_edge_are_one_edge_until_return_writes_one_name` | 1.879495 | 0.821845 | 1.057649 | 51 | 41 | 51 | 5 | 0 | 37 | 1.05738 | 0.06460 | 0.00000 |
| `export::an_export_worker_error_preserves_a_discard_warning_through_status_hover_and_timer_events` | 0.056082 | 0.055989 | 0.000093 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `export::revision_tests::a_destination_chosen_for_a_rebuild_is_guarded_while_waiting_for_the_mesh` | 0.068665 | 0.063839 | 0.004827 | 2 | 2 | 2 | 0 | 0 | 1 | 0.00413 | 0.00000 | 0.00298 |
| `export::revision_tests::a_panicking_encoder_releases_each_export_format_and_reports_a_reason` | 0.062845 | 0.057264 | 0.005581 | 2 | 2 | 2 | 0 | 0 | 1 | 0.00405 | 0.00000 | 0.00000 |
| `export::revision_tests::destination_reply_exports_the_bodies_present_after_the_picker_opened` | 0.144666 | 0.125888 | 0.018778 | 7 | 7 | 7 | 0 | 0 | 6 | 0.01358 | 0.00000 | 0.00000 |
| `export::revision_tests::exchange_restores_the_actual_file_that_arrived_for_either_format` | 0.003943 | 0.003943 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `export::revision_tests::save_picker_snapshots_the_document_at_the_reply` | 0.061754 | 0.060648 | 0.001106 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00790 |
| `export::revision_tests::step_reply_commits_the_displayed_property_before_checking_the_revision` | 0.071062 | 0.063560 | 0.007502 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00400 | 0.00000 | 0.00000 |
| `export::step::a_step_solid_and_its_product_are_named_after_the_part_or_else_the_document` | 0.441001 | 0.016305 | 0.424695 | 6 | 6 | 6 | 0 | 0 | 4 | 0.26282 | 0.00000 | 0.00000 |
| `export::step::step_explains_an_approximate_surviving_shell_the_same_way_in_the_window_and_cli` | 1.503175 | 1.161047 | 0.342128 | 8 | 8 | 6 | 0 | 0 | 1 | 0.34408 | 0.00000 | 0.00000 |
| `export::step::tests::only_settled_build_reasons_exclude_an_otherwise_writable_recipe` | 0.003305 | 0.000080 | 0.003225 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00192 | 0.00000 | 0.00000 |
| `export::step::tests::step_button_prepares_the_latest_revision_and_handles_substitute_panel_answers` | 0.381912 | 0.220594 | 0.161319 | 5 | 5 | 5 | 0 | 0 | 4 | 0.06892 | 0.00000 | 0.00555 |
| `export::step::the_step_worker_and_cli_write_the_exact_surviving_part_and_name_the_omitted_feature` | 0.104125 | 0.006470 | 0.097656 | 13 | 13 | 10 | 0 | 0 | 6 | 0.07471 | 0.00000 | 0.00000 |
| `export::tests::a_loose_sketch_never_counts_as_an_exported_body` | 0.000049 | 0.000049 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `export::tests::a_resized_primitive_keeps_its_preview_but_export_waits_for_the_new_mesh` | 0.004209 | 0.000435 | 0.003774 | 2 | 2 | 2 | 0 | 0 | 1 | 0.00392 | 0.00000 | 0.00000 |
| `export::tests::a_step_export_names_what_it_left_out_and_why_one_part_or_two` | 78.231063 | 3.446330 | 74.784732 | 1061 | 1061 | 1031 | 0 | 0 | 953 | 40.08902 | 0.00000 | 0.00000 |
| `export::tests::an_export_started_during_refinement_keeps_and_identifies_the_preview` | 0.033595 | 0.002480 | 0.031115 | 1 | 1 | 1 | 0 | 0 | 0 | 0.03141 | 0.00000 | 0.00000 |
| `export::tests::export_preserves_source_aliases_and_other_solid_documents` | 0.001993 | 0.001993 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `export::tests::export_refuses_a_dangling_link_to_a_document_name` | 0.000518 | 0.000518 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `export::tests::export_replacement_respects_permissions_and_relative_symlinks` | 0.002152 | 0.002152 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `export::tests::exporting_a_settled_fallback_reports_its_name_and_possible_chord_loss` | 0.061922 | 0.061096 | 0.000826 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00456 |
| `export::tests::only_a_visible_root_that_is_building_or_failed_prevents_export` | 0.003058 | 0.000267 | 0.002791 | 2 | 2 | 1 | 0 | 0 | 1 | 0.00282 | 0.00000 | 0.00000 |
| `export::tests::replacing_an_existing_export_publishes_the_complete_file_in_one_rename` | 0.002031 | 0.002031 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `export::tests::the_export_command_requires_exactly_an_output_and_a_document_and_leaves_normal_launches_alone` | 0.000020 | 0.000020 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `export::tests::the_exported_four_hole_plate_has_placed_bounds_of_forty_by_five_by_thirty` | 0.504281 | 0.016138 | 0.488143 | 2 | 2 | 2 | 0 | 0 | 0 | 0.49137 | 0.00000 | 0.00000 |
| `export::the_recovered_root_measure_and_stl_use_the_same_mesh_on_undo_redo_and_reopen` | 6.283306 | 0.029089 | 6.254217 | 14 | 14 | 11 | 0 | 0 | 10 | 6.26761 | 0.00000 | 0.00000 |
| `extrusion_ends::tests::a_standalone_mid_plane_uses_the_existing_both_sides_persistence` | 0.000213 | 0.000213 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `extrusion_ends::tests::a_stocked_extrusion_can_leave_mid_plane_in_one_undo_step` | 0.000069 | 0.000069 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `feature_dimensions::tests::a_rib_follows_its_stock_with_one_sketch_child_and_drives_its_own_thickness` | 0.000059 | 0.000059 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `feature_dimensions::tests::blind_and_through_holes_offer_only_their_numeric_drivers` | 0.000018 | 0.000018 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `feature_dimensions::tests::each_finish_dimension_edits_its_own_row_even_below_another_finish` | 0.000033 | 0.000033 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `feature_dimensions::tests::the_cut_depth_and_its_sketch_dimension_edit_their_owners_and_an_automatic_end_has_no_depth_label` | 0.000086 | 0.000086 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `features::a_cut_out_in_air_leaves_selection_history_and_geometry_untouched` | 0.000337 | 0.000083 | 0.000254 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `features::a_cut_tool_reads_as_positive_depth_and_preserves_either_drilling_direction` | 0.104313 | 0.104313 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `features::a_one_millimetre_pocket_removes_ten_cubic_millimetres_from_four_metres_of_stock` | 0.007291 | 0.000438 | 0.006853 | 1 | 1 | 1 | 0 | 0 | 0 | 0.00646 | 0.00000 | 0.00000 |
| `features::a_stocked_extrude_reports_a_boss_that_adds_nothing_or_does_not_touch` | 0.000472 | 0.000215 | 0.000257 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `features::cut_part_tests::a_cut_made_into_pieces_says_so_once_in_the_status_extrude_cut_and_revolve_cut_alike` | 0.484904 | 0.059461 | 0.425443 | 4 | 4 | 4 | 0 | 0 | 1 | 0.37679 | 0.00000 | 0.00000 |
| `features::cut_part_tests::a_projection_of_the_part_is_no_centreline_for_revolve_cut_or_revolve` | 0.000493 | 0.000493 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `features::cut_part_tests::extrude_cut_and_revolve_cut_choose_the_same_part_by_one_rule_however_they_are_pressed` | 6.736160 | 4.261198 | 2.474962 | 63 | 63 | 63 | 0 | 0 | 51 | 2.29467 | 0.00000 | 0.00000 |
| `features::cut_part_tests::the_sheave_groove_asks_for_its_axis_and_removes_the_hand_figure` | 2.240982 | 0.228150 | 2.012832 | 6 | 6 | 6 | 0 | 0 | 1 | 2.01754 | 0.00000 | 0.00000 |
| `features::drawn_axis_tests::an_axis_crossing_refuses_creation_and_edit_without_an_undo_step` | 0.000220 | 0.000220 | 0.000000 | 1 | 1 | 0 | 0 | 0 | 0 | 0.00001 | 0.00000 | 0.00000 |
| `features::drawn_axis_tests::revolve_uses_the_first_loose_line_and_the_axis_field_reads_and_writes_display_names` | 0.300725 | 0.163998 | 0.136728 | 3 | 3 | 3 | 0 | 0 | 1 | 0.13894 | 0.00000 | 0.00000 |
| `features::revolve_cut_tests::a_cut_through_to_the_axis_parts_the_shaft_and_one_over_the_whole_part_is_refused` | 0.198544 | 0.002776 | 0.195769 | 3 | 3 | 2 | 0 | 0 | 0 | 0.19083 | 0.00000 | 0.00000 |
| `features::revolve_cut_tests::a_revolve_of_a_sketch_on_a_face_adds_to_its_part_unless_separate_body_is_ticked` | 0.079002 | 0.001987 | 0.077015 | 6 | 6 | 6 | 0 | 0 | 5 | 0.07396 | 0.00000 | 0.00000 |
| `features::revolve_cut_tests::revolve_cut_pressed_in_the_sketch_asks_its_axis_as_revolve_does_and_cuts_the_groove_in_one_step` | 0.312749 | 0.004761 | 0.307987 | 3 | 3 | 3 | 0 | 0 | 1 | 0.30380 | 0.00000 | 0.00000 |
| `features::revolve_cut_tests::revolve_cut_takes_the_one_centreline_and_refuses_in_the_words_revolve_and_extrude_cut_use` | 0.001260 | 0.000283 | 0.000977 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `features::revolve_feature_entry_validates_before_changing_the_sketch` | 0.000077 | 0.000071 | 0.000006 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `features::tests::a_cut_on_a_low_ledge_goes_into_the_material_under_its_outline` | 0.061409 | 0.000949 | 0.060460 | 2 | 2 | 2 | 0 | 0 | 0 | 0.05755 | 0.00000 | 0.00000 |
| `features::tests::a_nested_sketch_plane_carries_the_rotation_and_translation_of_each_ancestor` | 0.000087 | 0.000087 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `features::tests::a_reference_plane_cut_finds_one_part_and_names_two_candidates` | 0.232874 | 0.001437 | 0.231438 | 12 | 12 | 12 | 0 | 0 | 5 | 0.22457 | 0.00000 | 0.00000 |
| `features::tests::a_sketch_is_shown_while_its_feature_has_failed_or_waits_and_hidden_once_it_builds` | 0.002520 | 0.000413 | 0.002107 | 1 | 1 | 1 | 0 | 0 | 0 | 0.00222 | 0.00000 | 0.00000 |
| `features::tests::an_automatic_cut_with_no_part_in_reach_keeps_the_unused_sketch_selected` | 0.042541 | 0.000288 | 0.042253 | 6 | 6 | 6 | 0 | 0 | 2 | 0.04129 | 0.00000 | 0.00000 |
| `features::tests::editing_keeps_history_save_tree_and_views_available_and_guards_model_commands` | 0.000078 | 0.000078 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `features::tests::editing_the_original_l_rebuilds_the_same_cut_with_a_larger_volume` | 0.075800 | 0.002123 | 0.073676 | 2 | 2 | 2 | 0 | 0 | 0 | 0.07217 | 0.00000 | 0.00000 |
| `features::tests::extrude_cut_accepts_either_selection_order_as_one_undo_step` | 0.004630 | 0.000297 | 0.004333 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `features::tests::extrude_cut_finds_the_material_under_a_mirrored_pattern_instance` | 0.067115 | 0.001044 | 0.066071 | 2 | 2 | 2 | 0 | 0 | 0 | 0.06305 | 0.00000 | 0.00000 |
| `features::tests::feature_commands_refuse_missing_empty_body_and_nested_sketch_selections_without_edits` | 0.000086 | 0.000086 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `features::tests::moving_a_revolved_outline_across_its_axis_is_refused_in_plain_words` | 0.000110 | 0.000110 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `features::tests::only_root_selected_or_edited_sketches_are_shown_and_only_the_editor_is_active` | 0.000063 | 0.000063 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `features::tests::outline_fields_edit_the_picked_id_preserve_other_outlines_and_reject_bad_values` | 0.000106 | 0.000106 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `features::tests::revolve_commits_only_a_successful_engine_turn_of_the_current_sketch` | 0.050494 | 0.050494 | 0.000000 | 2 | 2 | 0 | 0 | 0 | 0 | 0.00001 | 0.00000 | 0.00000 |
| `features::tests::starting_a_base_plane_sketch_selects_it_and_finishing_an_empty_root_removes_it` | 0.000035 | 0.000035 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `features::tests::undoing_and_redoing_the_feature_restores_and_hides_the_unselected_sketch` | 0.000057 | 0.000057 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `features::the_notched_cut_over_a_stepped_plate_removes_the_same_material_after_reopening` | 0.090048 | 0.001244 | 0.088804 | 2 | 2 | 2 | 0 | 0 | 0 | 0.08797 | 0.00000 | 0.00000 |
| `field_choices::tests::a_construction_plane_offers_standard_supports_only_when_its_from_field_is_editable` | 0.000042 | 0.000042 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `field_choices::tests::a_picked_direction_stays_available_and_a_revolve_lists_its_own_loose_lines` | 0.000107 | 0.000107 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `field_choices::tests::choosing_a_word_from_the_list_edits_the_field_as_typing_it_would` | 0.055745 | 0.054064 | 0.001680 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `field_choices::tests::every_list_button_is_named_for_its_field_not_for_its_slot` | 0.000044 | 0.000044 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `field_choices::tests::mirror_waiting_for_its_plane_lists_reference_planes_and_the_standard_three_and_a_choice_ends_the_wait` | 0.109938 | 0.108530 | 0.001408 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `field_choices::tests::sketch_row_direction_is_chosen_from_x_y_or_line_and_waits_for_apply` | 0.053963 | 0.053963 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `field_choices::tests::the_panel_offers_the_words_each_feature_accepts_and_leaves_numeric_fields_alone` | 0.000064 | 0.000064 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `field_number::tests::angles_convert_to_degrees_and_counts_accept_only_unitless_whole_results` | 0.000011 | 0.000011 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `field_number::tests::dimensions_follow_products_quotients_and_suffixes` | 0.000011 | 0.000011 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `field_number::tests::length_fields_evaluate_units_precedence_grouping_and_old_number_spellings` | 0.000010 | 0.000010 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `field_number::tests::malformed_values_and_nonfinite_results_are_refused_with_a_reason` | 0.000013 | 0.000013 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `fields::tests::a_depth_typed_for_a_cut_names_the_end_that_is_set` | 0.000129 | 0.000129 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `fields::tests::a_picked_paths_corners_are_written_as_lengths_are` | 0.000661 | 0.000661 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `fields::tests::a_rename_to_another_rows_name_is_refused_and_an_older_file_says_so_on_open` | 0.000032 | 0.000032 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `fields::tests::dimensions_from_geometry::a_clicked_length_stores_what_it_shows_and_the_sketch_is_solved_to_it` | 0.000161 | 0.000161 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `fields::tests::dimensions_from_geometry::a_dimension_on_what_the_sketch_already_fixes_is_refused_as_before_and_nothing_moves` | 0.000827 | 0.000827 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `fields::tests::dimensions_from_geometry::a_distance_the_part_already_fixes_is_refused_without_moving_the_point` | 0.002532 | 0.000506 | 0.002026 | 1 | 1 | 1 | 0 | 0 | 0 | 0.00208 | 0.00000 | 0.00000 |
| `fields::tests::dimensions_from_geometry::a_measure_loses_only_the_solvers_noise_and_the_edit_field_shows_every_stored_digit` | 0.000012 | 0.000012 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `fields::tests::dimensions_from_geometry::a_typed_value_keeps_every_digit_and_a_size_already_fixed_is_refused_as_before` | 0.000447 | 0.000447 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `fields::tests::dimensions_from_geometry::every_kind_of_clicked_dimension_takes_the_value_as_written` | 0.000175 | 0.000175 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `fields::tests::every_length_and_angle_field_shows_the_stored_number` | 0.003293 | 0.003293 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `fields::tests::leaving_a_rounded_field_alone_preserves_the_typed_precision_and_history` | 0.000031 | 0.000031 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `fields::tests::numbers_show_without_trailing_zeros` | 0.000009 | 0.000009 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `fields::tests::panels::edge_distances_panel_refresh` | 0.057335 | 0.054994 | 0.002341 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00213 | 0.00000 | 0.00000 |
| `fields::tests::panels::edge_distances_worker_reply` | 0.055260 | 0.053041 | 0.002219 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00208 | 0.00000 | 0.00000 |
| `fields::tests::panels::flat_hole_panel_refresh` | 0.054025 | 0.051792 | 0.002233 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00210 | 0.00000 | 0.00000 |
| `fields::tests::panels::flat_hole_worker_reply` | 0.055009 | 0.052690 | 0.002319 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00217 | 0.00000 | 0.00000 |
| `fields::tests::panels::picked_sketch_point` | 0.053210 | 0.053210 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `fields::tests::panels::placement_and_attached_placement` | 0.057603 | 0.055193 | 0.002410 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00230 | 0.00000 | 0.00000 |
| `fields::tests::panels::radial_hole_before_the_guide` | 0.087475 | 0.054219 | 0.033256 | 1 | 1 | 1 | 0 | 0 | 0 | 0.03234 | 0.00000 | 0.00000 |
| `fields::tests::panels::radial_hole_when_the_guide_arrives` | 0.085852 | 0.053684 | 0.032168 | 1 | 1 | 1 | 0 | 0 | 1 | 0.03128 | 0.00000 | 0.00000 |
| `fields::tests::panels::section_offset` | 0.051887 | 0.051844 | 0.000043 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `fields::tests::property_edits_report_the_name_or_value_and_its_units` | 0.000035 | 0.000035 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `fields::tests::return_commits_and_escape_restores_the_field_before_focus_goes_to_the_view` | 0.000014 | 0.000014 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `file_commands::tests::a_dirty_window_close_waits_for_one_of_three_answers_and_cancel_keeps_the_edit` | 0.052132 | 0.052058 | 0.000074 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `file_commands::tests::a_failed_save_disarms_new_and_preserves_the_active_document` | 0.051468 | 0.051396 | 0.000071 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00016 |
| `file_commands::tests::a_non_unicode_launch_path_keeps_its_original_bytes` | 0.000015 | 0.000015 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `file_commands::tests::a_waiting_file_worker_leaves_view_commands_live_and_preserves_the_busy_status` | 0.051397 | 0.051349 | 0.000048 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00010 |
| `file_commands::tests::close_save_waits_for_publication_and_a_conflict_keeps_the_document_open` | 0.064628 | 0.062442 | 0.002186 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.01012 |
| `file_commands::tests::explicit_save_as_after_a_conflict_establishes_the_new_disk_version` | 0.074789 | 0.072274 | 0.002515 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.01666 |
| `file_commands::tests::export_dialog_answers_report_cancellation_success_and_write_errors` | 0.071484 | 0.067470 | 0.004014 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00206 | 0.00000 | 0.00903 |
| `file_commands::tests::export_panel_reply_uses_the_save_worker_and_keeps_the_document_modified` | 0.061408 | 0.058821 | 0.002587 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00196 | 0.00000 | 0.00433 |
| `file_commands::tests::file_dialog_replies_respect_the_rendered_name_field` | 0.064934 | 0.063609 | 0.001325 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00765 |
| `file_commands::tests::file_operations_keep_the_live_document_until_the_ui_accepts_the_result` | 0.062828 | 0.061436 | 0.001391 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00655 |
| `file_commands::tests::final_shutdown_waits_for_an_unacknowledged_save` | 0.055830 | 0.055169 | 0.000661 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `file_commands::tests::first_save_reports_a_collision_even_when_the_folder_refuses_staging` | 0.056107 | 0.055970 | 0.000137 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00228 |
| `file_commands::tests::native_quit_checks_unsaved_changes_and_waits_for_file_work` | 0.067741 | 0.065768 | 0.001973 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.01263 |
| `file_commands::tests::only_a_dialog_name_without_an_extension_gets_a_suffix` | 0.000015 | 0.000015 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `file_commands::tests::open_rechecks_a_feature_committed_while_the_chooser_was_up` | 0.056871 | 0.054943 | 0.001928 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00083 |
| `file_commands::tests::open_reports_adjustments_in_the_window_and_save_clears_the_modified_state` | 0.062831 | 0.061667 | 0.001163 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00925 |
| `file_commands::tests::remote_quit_bypasses_discard_and_shutdown_finishes_the_save` | 0.054784 | 0.053732 | 0.001051 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00018 |
| `file_commands::tests::save_encodes_the_submitted_step_snapshot_on_the_file_worker` | 0.065270 | 0.062715 | 0.002555 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.01056 |
| `file_commands::tests::save_refuses_a_document_that_appeared_after_startup` | 0.054891 | 0.054737 | 0.000154 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00106 |
| `file_commands::tests::save_refuses_changed_bytes_after_open_and_after_its_own_save` | 0.101740 | 0.066121 | 0.035619 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.01283 |
| `file_commands::tests::the_chooser_and_launch_path_offer_the_same_open_conflict_choice` | 0.056802 | 0.056372 | 0.000430 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00062 |
| `finish::edge_hole::tests::a_failed_input_ends_two_edge_placement_with_its_build_reason` | 0.051508 | 0.051401 | 0.000107 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `finish::edge_hole::tests::edge_placement_while_rolled_back_draws_the_hole_and_resolves_edges_on_its_input` | 0.052370 | 0.050416 | 0.001954 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00207 | 0.00000 | 0.00000 |
| `finish::edge_hole::tests::the_two_edge_hole_can_start_over_after_losing_its_worker` | 0.052924 | 0.050647 | 0.002277 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00207 | 0.00000 | 0.00000 |
| `finish::face_sketch::a_fin_piece_finds_the_whole_plane_behind_the_rollback_marker_and_its_border_ahead_of_it` | 0.185300 | 0.008061 | 0.177238 | 6 | 6 | 6 | 0 | 0 | 3 | 0.18017 | 0.00000 | 0.00000 |
| `finish::face_sketch::tests::a_cut_inside_a_later_union_keeps_its_sketch_on_the_body_it_cuts` | 0.348696 | 0.111439 | 0.237257 | 12 | 12 | 12 | 0 | 0 | 9 | 0.23209 | 0.00000 | 0.00000 |
| `finish::face_sketch::tests::a_new_cap_of_a_bent_rib_takes_a_fixed_sketch_while_its_stock_keeps_its_name` | 0.025605 | 0.006149 | 0.019456 | 3 | 3 | 2 | 0 | 0 | 0 | 0.02000 | 0.00000 | 0.00000 |
| `finish::face_sketch::tests::a_new_face_sketch_can_snap_to_its_first_corner_before_the_scene_worker_returns` | 0.002283 | 0.000320 | 0.001963 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00206 | 0.00000 | 0.00000 |
| `finish::face_sketch::tests::a_sketch_with_nothing_built_moves_to_another_part_and_undo_and_redo_carry_it` | 0.055467 | 0.051666 | 0.003801 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00383 | 0.00000 | 0.00000 |
| `finish::face_sketch::tests::an_attached_sketch_under_a_joined_boss_is_shown_its_stock_and_takes_a_face_of_it` | 0.113480 | 0.105137 | 0.008343 | 3 | 3 | 3 | 0 | 0 | 3 | 0.00651 | 0.00000 | 0.00000 |
| `finish::face_sketch::tests::an_exact_command_preview_waits_for_its_face_names_and_a_new_selection_cancels_the_request` | 0.055738 | 0.053861 | 0.001878 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00191 | 0.00000 | 0.00000 |
| `finish::face_sketch::tests::an_unnamed_flat_face_creates_one_fixed_sketch_at_the_hit_height` | 0.001941 | 0.000193 | 0.001747 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00176 | 0.00000 | 0.00000 |
| `finish::face_sketch::tests::either_flat_end_of_the_sample_sweep_and_loft_takes_a_fixed_sketch` | 0.033760 | 0.033760 | 0.000000 | 4 | 4 | 0 | 0 | 0 | 0 | 0.00003 | 0.00000 | 0.00000 |
| `finish::face_sketch::tests::indistinguishable_middle_pieces_each_start_on_the_clicked_plane_without_a_reference` | 0.023568 | 0.000532 | 0.023036 | 1 | 1 | 1 | 0 | 0 | 0 | 0.02318 | 0.00000 | 0.00000 |
| `finish::face_sketch::tests::replace_reference_onto_another_part_is_refused_at_every_door_and_changes_nothing` | 0.162273 | 0.150517 | 0.011756 | 5 | 5 | 5 | 0 | 0 | 5 | 0.01020 | 0.00000 | 0.00000 |
| `finish::face_sketch::tests::replace_reference_switches_to_face_picking_and_keeps_the_joined_boss_on_its_input` | 0.055835 | 0.052777 | 0.003058 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00206 | 0.00000 | 0.00000 |
| `finish::face_sketch::the_fins_top_has_the_same_name_on_both_sides_of_the_history_marker` | 0.599433 | 0.013526 | 0.585907 | 8 | 8 | 8 | 0 | 0 | 3 | 0.59246 | 0.00000 | 0.00000 |
| `finish::hole_points::tests::a_new_hole_from_a_plane_keeps_the_side_of_the_part_the_plane_was_on` | 0.005686 | 0.000724 | 0.004962 | 3 | 3 | 3 | 0 | 0 | 3 | 0.00523 | 0.00000 | 0.00000 |
| `finish::hole_points::tests::a_point_on_the_origin_is_a_pickable_hole_position_with_a_removable_snap` | 0.000116 | 0.000116 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `finish::hole_points::tests::hole_with_a_sketch_selected_drills_at_its_points_and_one_undo_takes_it_back` | 0.000038 | 0.000038 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `finish::hole_points::tests::sketch_points_resolves_the_single_holes_face_on_the_worker` | 0.052796 | 0.050744 | 0.002052 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00204 | 0.00000 | 0.00000 |
| `finish::hole_points::tests::sketch_points_says_why_a_new_selection_or_edit_cancelled_it` | 0.101442 | 0.097355 | 0.004087 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00407 | 0.00000 | 0.00000 |
| `finish::hole_points::tests::the_point_tool_places_one_point_per_click` | 0.000062 | 0.000062 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `finish::radial_hole::tests::displayed_cylinder_coordinates_keep_the_saved_millionth` | 0.000009 | 0.000009 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `finish::tests::a_centred_hole_and_its_two_kinds_of_repeat_follow_the_middle_of_a_widened_face` | 0.791895 | 0.008149 | 0.783746 | 13 | 13 | 13 | 0 | 0 | 0 | 0.78956 | 0.00000 | 0.00000 |
| `finish::tests::a_chamfer_above_a_failed_fillet_builds_on_the_surviving_placed_body` | 0.067884 | 0.001539 | 0.066345 | 6 | 6 | 6 | 0 | 0 | 1 | 0.06703 | 0.00000 | 0.00000 |
| `finish::tests::a_command_check_given_up_for_time_still_makes_its_row_with_the_shown_names` | 0.007104 | 0.000582 | 0.006522 | 4 | 4 | 4 | 0 | 0 | 4 | 0.00649 | 0.00000 | 0.00000 |
| `finish::tests::a_command_on_a_preview_saves_the_exact_edge_in_its_single_undo_step` | 0.005023 | 0.002028 | 0.002995 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00309 | 0.00000 | 0.00000 |
| `finish::tests::a_delivered_hole_input_prepares_its_missing_face_fields_off_the_ui_thread` | 0.262858 | 0.258440 | 0.004418 | 1 | 0 | 1 | 0 | 0 | 1 | 0.00393 | 0.00000 | 0.00000 |
| `finish::tests::a_failed_modifier_edit_keeps_the_previous_root_mesh_and_marks_the_failed_row_even_when_nested` | 6.301840 | 0.016616 | 6.285224 | 11 | 11 | 8 | 0 | 0 | 5 | 6.29869 | 0.00000 | 0.00000 |
| `finish::tests::a_failed_named_hole_rebuild_between_two_new_commands_does_not_disarm_discard` | 0.336758 | 0.266803 | 0.069954 | 6 | 3 | 5 | 0 | 0 | 2 | 0.06940 | 0.00000 | 0.00000 |
| `finish::tests::a_feature_reply_and_its_field_retry_preserve_a_newer_discard_request` | 0.197026 | 0.122224 | 0.074802 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00175 | 0.00000 | 0.00000 |
| `finish::tests::a_hole_command_retires_the_previous_panel_before_another_keystroke` | 0.302837 | 0.121047 | 0.181790 | 7 | 7 | 7 | 0 | 0 | 5 | 0.17634 | 0.00000 | 0.00000 |
| `finish::tests::a_hole_depth_is_chosen_from_blind_and_through_all` | 0.059724 | 0.001180 | 0.058544 | 3 | 3 | 3 | 0 | 0 | 3 | 0.05911 | 0.00000 | 0.00000 |
| `finish::tests::a_hole_rounds_to_the_face_grid_and_stays_on_a_slanted_plane` | 0.006818 | 0.000337 | 0.006480 | 2 | 2 | 2 | 0 | 0 | 1 | 0.00639 | 0.00000 | 0.00000 |
| `finish::tests::a_lost_edge_can_be_repaired_on_a_fillet_that_built_without_an_earlier_hole` | 0.369656 | 0.283300 | 0.086356 | 18 | 8 | 12 | 0 | 0 | 10 | 0.08275 | 0.00000 | 0.00000 |
| `finish::tests::a_named_hole_edited_and_saved_in_mesh_mode_reopens_on_the_same_drill_axis` | 0.123943 | 0.005099 | 0.118844 | 6 | 6 | 6 | 0 | 0 | 4 | 0.11999 | 0.00000 | 0.00000 |
| `finish::tests::a_named_holes_xy_fields_and_centre_edit_its_current_rotated_face` | 0.178000 | 0.003105 | 0.174895 | 8 | 8 | 8 | 0 | 0 | 5 | 0.17656 | 0.00000 | 0.00000 |
| `finish::tests::a_nested_suppressed_finish_can_expose_its_own_input_even_when_the_parent_hides_it` | 0.242845 | 0.057075 | 0.185771 | 8 | 8 | 8 | 0 | 0 | 5 | 0.18712 | 0.00000 | 0.00000 |
| `finish::tests::a_new_fillet_answered_without_names_keeps_the_picked_name` | 0.020777 | 0.002893 | 0.017884 | 4 | 4 | 4 | 0 | 0 | 4 | 0.01819 | 0.00000 | 0.00000 |
| `finish::tests::a_pending_hole_commits_its_requested_recipe_when_refinement_renumbers_its_face` | 0.063722 | 0.001240 | 0.062481 | 3 | 3 | 3 | 0 | 0 | 3 | 0.06301 | 0.00000 | 0.00000 |
| `finish::tests::a_planar_hole_offset_return_and_save_wait_for_the_refined_coordinates` | 0.259094 | 0.129885 | 0.129209 | 6 | 6 | 6 | 0 | 0 | 5 | 0.12718 | 0.00000 | 0.00000 |
| `finish::tests::a_refused_modifier_returns_the_engine_reason_and_preserves_picks_history_and_selection` | 0.083292 | 0.002505 | 0.080786 | 14 | 14 | 10 | 0 | 0 | 8 | 0.08071 | 0.00000 | 0.00000 |
| `finish::tests::a_repair_answered_without_names_keeps_the_picked_name` | 0.037168 | 0.003579 | 0.033589 | 7 | 7 | 7 | 0 | 0 | 6 | 0.03413 | 0.00000 | 0.00000 |
| `finish::tests::a_repaired_shell_names_its_new_opening_with_the_current_document_label` | 0.056723 | 0.001479 | 0.055244 | 6 | 6 | 6 | 0 | 0 | 3 | 0.05563 | 0.00000 | 0.00000 |
| `finish::tests::a_size_edit_without_a_resolved_face_never_anchors_the_stored_click` | 0.000073 | 0.000073 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `finish::tests::a_sketch_on_a_turned_copy_uses_the_orientation_of_the_picked_cap` | 0.006673 | 0.000449 | 0.006224 | 1 | 1 | 1 | 0 | 0 | 0 | 0.00637 | 0.00000 | 0.00000 |
| `finish::tests::a_sketch_on_the_underside_names_the_actual_face_and_a_free_sketch_keeps_its_grid` | 0.031270 | 0.000535 | 0.030735 | 1 | 1 | 1 | 0 | 0 | 1 | 0.03099 | 0.00000 | 0.00000 |
| `finish::tests::a_stocked_boss_with_an_overlapping_profile_is_not_committed_while_its_preview_is_checked` | 0.002297 | 0.000286 | 0.002011 | 2 | 2 | 1 | 0 | 0 | 1 | 0.00183 | 0.00000 | 0.00000 |
| `finish::tests::a_timed_out_fillet_keeps_the_entered_radius_and_the_picked_edge_name` | 0.004000 | 0.000323 | 0.003676 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00367 | 0.00000 | 0.00000 |
| `finish::tests::a_worker_reply_cannot_finish_an_older_command_or_a_different_pick` | 1.566783 | 0.004451 | 1.562332 | 3 | 3 | 3 | 0 | 0 | 2 | 1.56580 | 0.00000 | 0.00000 |
| `finish::tests::all_five_finishing_tools_are_blocked_while_drawing` | 0.002083 | 0.000190 | 0.001893 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00188 | 0.00000 | 0.00000 |
| `finish::tests::all_four_finishing_commands_wrap_the_shown_stock_below_the_rollback_anchor` | 1.656165 | 0.006661 | 1.649504 | 10 | 10 | 10 | 0 | 0 | 6 | 1.65368 | 0.00000 | 0.00000 |
| `finish::tests::an_entry_outside_a_resized_named_face_keeps_its_coordinates_and_can_be_centred` | 0.128851 | 0.002100 | 0.126751 | 7 | 7 | 7 | 0 | 0 | 3 | 0.12782 | 0.00000 | 0.00000 |
| `finish::tests::another_delivery_for_a_ready_hole_does_not_replace_an_offset_being_typed` | 0.333906 | 0.266424 | 0.067482 | 4 | 4 | 4 | 0 | 0 | 4 | 0.06733 | 0.00000 | 0.00000 |
| `finish::tests::centre_and_coordinates_can_use_a_replacement_face_before_the_buried_hole_is_rebuilt` | 0.165053 | 0.054684 | 0.110369 | 7 | 7 | 7 | 0 | 0 | 6 | 0.11113 | 0.00000 | 0.00000 |
| `finish::tests::centre_on_a_boss_tracks_its_axis_after_reopening_and_xy_releases_it` | 0.188715 | 0.004785 | 0.183929 | 6 | 6 | 6 | 0 | 0 | 0 | 0.18725 | 0.00000 | 0.00000 |
| `finish::tests::centre_uses_just_the_picked_boss_even_with_another_top_in_the_same_plane` | 0.150851 | 0.001878 | 0.148973 | 1 | 1 | 1 | 0 | 0 | 0 | 0.15011 | 0.00000 | 0.00000 |
| `finish::tests::centring_and_typing_keep_the_drill_on_the_inclined_upper_plate` | 0.011175 | 0.000356 | 0.010818 | 1 | 1 | 1 | 0 | 0 | 0 | 0.01084 | 0.00000 | 0.00000 |
| `finish::tests::choosing_a_split_cap_repairs_the_same_blind_hole_and_reopens_on_that_half` | 0.140740 | 0.003140 | 0.137600 | 7 | 7 | 7 | 0 | 0 | 3 | 0.13936 | 0.00000 | 0.00000 |
| `finish::tests::choosing_another_named_piece_of_the_same_top_reports_the_piece_and_can_be_undone` | 0.137031 | 0.003322 | 0.133709 | 5 | 5 | 5 | 0 | 0 | 2 | 0.13558 | 0.00000 | 0.00000 |
| `finish::tests::choosing_the_piece_that_contains_a_hole_keeps_its_place_after_reopening` | 0.140709 | 0.003253 | 0.137457 | 7 | 7 | 7 | 0 | 0 | 5 | 0.13925 | 0.00000 | 0.00000 |
| `finish::tests::drilling_a_finished_body_keeps_its_face_ready_for_the_new_hole` | 0.062435 | 0.001352 | 0.061083 | 3 | 3 | 3 | 0 | 0 | 3 | 0.06169 | 0.00000 | 0.00000 |
| `finish::tests::editing_a_legacy_bores_size_anchors_its_resolved_centre_in_the_same_undo_step` | 0.002362 | 0.000398 | 0.001964 | 1 | 1 | 1 | 0 | 0 | 0 | 0.00205 | 0.00000 | 0.00000 |
| `finish::tests::empty_hole_coordinates_answer_as_sizes_do_and_signed_zero_reads_zero` | 0.063872 | 0.001126 | 0.062746 | 3 | 3 | 3 | 0 | 0 | 2 | 0.06334 | 0.00000 | 0.00000 |
| `finish::tests::empty_property_and_section_fields_show_no_sample_text` | 0.055539 | 0.055539 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `finish::tests::escape_cancels_a_pending_hole_by_name_and_its_reply_cannot_replace_the_notice` | 0.060843 | 0.053644 | 0.007199 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00398 | 0.00000 | 0.00000 |
| `finish::tests::extrude_cut_points_toward_the_body_from_its_top_or_from_the_ground` | 0.099155 | 0.001855 | 0.097301 | 4 | 4 | 4 | 0 | 0 | 2 | 0.09353 | 0.00000 | 0.00000 |
| `finish::tests::extruding_a_sketch_with_one_body_adds_material_as_one_undo_step_in_either_order` | 0.017291 | 0.000948 | 0.016343 | 4 | 4 | 4 | 0 | 0 | 3 | 0.01564 | 0.00000 | 0.00000 |
| `finish::tests::fillet_and_chamfer_use_chain_middles_or_all_edges_and_commit_one_undo_step` | 1.574008 | 0.008519 | 1.565489 | 10 | 10 | 10 | 0 | 0 | 8 | 1.57148 | 0.00000 | 0.00000 |
| `finish::tests::finishes_use_the_measured_mirror_before_and_after_its_offset_changes` | 0.541481 | 0.008840 | 0.532641 | 24 | 24 | 24 | 0 | 0 | 15 | 0.53804 | 0.00000 | 0.00000 |
| `finish::tests::finishing_a_reopened_sketch_on_the_bracket_scans_no_body_triangles_on_the_ui_thread` | 1.074737 | 0.007841 | 1.066897 | 1 | 1 | 1 | 0 | 0 | 0 | 1.07283 | 0.00000 | 0.00000 |
| `finish::tests::hole_fields_move_the_stored_pick_on_its_face_and_refuse_a_point_outside` | 0.114629 | 0.055422 | 0.059207 | 3 | 3 | 3 | 0 | 0 | 2 | 0.05943 | 0.00000 | 0.00000 |
| `finish::tests::hole_offsets_have_no_editable_field_until_the_source_face_is_available` | 0.110963 | 0.052975 | 0.057988 | 3 | 3 | 3 | 0 | 0 | 3 | 0.05853 | 0.00000 | 0.00000 |
| `finish::tests::hole_on_a_round_face_says_how_a_hole_is_drilled_there` | 0.031118 | 0.000390 | 0.030728 | 1 | 1 | 1 | 0 | 0 | 0 | 0.03091 | 0.00000 | 0.00000 |
| `finish::tests::hole_panel_replies_follow_the_selected_hole_its_input_and_its_revision` | 0.118332 | 0.055256 | 0.063076 | 4 | 4 | 4 | 0 | 0 | 3 | 0.06546 | 0.00000 | 0.00000 |
| `finish::tests::modifier_parameters_suppression_and_removal_edit_the_selected_feature_in_single_steps` | 1.653361 | 0.007260 | 1.646101 | 14 | 14 | 14 | 0 | 0 | 13 | 1.65022 | 0.00000 | 0.00000 |
| `finish::tests::one_selected_face_sketch_joins_or_cuts_its_support_and_can_still_extrude_separately` | 0.015580 | 0.001305 | 0.014275 | 8 | 8 | 8 | 0 | 0 | 8 | 0.01006 | 0.00000 | 0.00000 |
| `finish::tests::opening_a_face_boss_keeps_the_complete_preview_while_a_cold_open_recovers_the_stock` | 0.014358 | 0.001229 | 0.013129 | 11 | 10 | 8 | 0 | 0 | 6 | 0.01325 | 0.00000 | 0.00000 |
| `finish::tests::other_end_pressed_before_the_resized_input_arrives_uses_the_new_span` | 0.781473 | 0.614467 | 0.167006 | 4 | 2 | 4 | 1 | 0 | 2 | 0.16328 | 0.05198 | 0.00000 |
| `finish::tests::reading_a_moved_sketch_plane_and_flushing_fields_never_commits_the_workers_placement` | 0.060402 | 0.056356 | 0.004045 | 4 | 4 | 4 | 0 | 0 | 3 | 0.00422 | 0.00000 | 0.00000 |
| `finish::tests::reopening_a_fillet_with_a_deleted_edge_shows_the_surviving_extrusion` | 0.274809 | 0.260101 | 0.014708 | 6 | 1 | 6 | 1 | 0 | 4 | 0.01373 | 0.00001 | 0.00000 |
| `finish::tests::selecting_a_buried_repair_keeps_the_picture_until_its_own_input_can_be_picked` | 0.121063 | 0.057181 | 0.063882 | 5 | 5 | 5 | 0 | 0 | 3 | 0.06461 | 0.00000 | 0.00000 |
| `finish::tests::selecting_a_failed_buried_hole_exposes_its_input_and_keeps_the_repair_on_that_row` | 0.246752 | 0.056196 | 0.190556 | 9 | 9 | 9 | 0 | 0 | 7 | 0.19214 | 0.00000 | 0.00000 |
| `finish::tests::selecting_a_hole_on_the_bracket_never_scans_its_cached_input_on_the_ui_thread` | 1.553164 | 0.066539 | 1.486625 | 2 | 2 | 2 | 0 | 0 | 0 | 1.47590 | 0.00000 | 0.00000 |
| `finish::tests::shell_and_hole_open_the_clicked_face_and_undo_restores_the_source` | 0.091051 | 0.001963 | 0.089088 | 6 | 6 | 6 | 0 | 0 | 4 | 0.08996 | 0.00000 | 0.00000 |
| `finish::tests::sketch_points_takes_the_face_its_placement_resolved_on_the_worker` | 0.002413 | 0.000358 | 0.002055 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00212 | 0.00000 | 0.00000 |
| `finish::tests::sketching_on_each_side_of_a_moved_rotated_box_places_its_four_corners_in_world_space` | 0.023804 | 0.002187 | 0.021617 | 12 | 12 | 12 | 0 | 0 | 11 | 0.02193 | 0.00000 | 0.00000 |
| `finish::tests::snapping_a_preview_hole_across_a_gap_cannot_name_the_other_plates_face` | 0.007996 | 0.000553 | 0.007443 | 1 | 1 | 1 | 0 | 0 | 0 | 0.00759 | 0.00000 | 0.00000 |
| `finish::tests::suppressing_a_failed_shell_names_it_suppressed_even_while_its_input_fails` | 0.001808 | 0.000175 | 0.001633 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00161 | 0.00000 | 0.00000 |
| `finish::tests::suppressing_a_finish_exposes_the_control_to_replace_its_pick_in_place` | 0.116694 | 0.055210 | 0.061484 | 3 | 3 | 3 | 0 | 0 | 3 | 0.06205 | 0.00000 | 0.00000 |
| `finish::tests::the_created_hole_notice_waits_for_editable_coordinates_and_preserves_newer_feedback` | 0.655137 | 0.523705 | 0.131432 | 8 | 6 | 8 | 1 | 0 | 8 | 0.13128 | 0.00348 | 0.00000 |
| `finish::tests::the_exact_from_end_readout_updates_an_old_value_without_replacing_typed_text` | 0.081933 | 0.052430 | 0.029503 | 1 | 1 | 1 | 0 | 0 | 1 | 0.02862 | 0.00000 | 0.00000 |
| `finish::tests::the_face_hint_worker_distinguishes_a_surface_from_an_interior_plane_and_preserves_new_status` | 0.160662 | 0.154774 | 0.005888 | 3 | 3 | 3 | 0 | 0 | 3 | 0.00577 | 0.00000 | 0.00000 |
| `finish::tests::the_finished_bracket_rebuilds_its_pocket_and_through_holes_after_a_radius_edit` | 1.452342 | 0.036142 | 1.416200 | 35 | 35 | 35 | 0 | 0 | 20 | 1.42787 | 0.00000 | 0.00000 |
| `finish::tests::the_finishing_tools_explain_wrong_picks_and_leave_the_document_alone` | 0.021686 | 0.007317 | 0.014369 | 5 | 5 | 5 | 0 | 0 | 4 | 0.02039 | 0.00000 | 0.00000 |
| `finish::tests::the_first_radius_edit_can_preview_with_the_commands_verified_edge` | 0.073539 | 0.055151 | 0.018388 | 3 | 3 | 3 | 0 | 0 | 2 | 0.01677 | 0.00000 | 0.00000 |
| `finish::tests::the_hole_depth_accepts_numbers_empty_and_through_and_keeps_invalid_edits_out_of_history` | 0.064834 | 0.001115 | 0.063720 | 3 | 3 | 3 | 0 | 0 | 3 | 0.06423 | 0.00000 | 0.00000 |
| `finish::tests::the_worker_validates_the_exact_solid_the_document_will_rebuild` | 3.447769 | 0.013075 | 3.434694 | 16 | 16 | 16 | 0 | 0 | 11 | 3.44394 | 0.00000 | 0.00000 |
| `finish::tests::typed_radial_coordinates_survive_an_input_rebuild_and_the_next_return` | 0.393384 | 0.312016 | 0.081368 | 2 | 1 | 2 | 0 | 0 | 1 | 0.08035 | 0.00000 | 0.00000 |
| `finish::tests::typing_both_hole_coordinates_can_cross_a_void_in_either_order_with_one_undo` | 0.396601 | 0.116060 | 0.280541 | 2 | 2 | 2 | 0 | 0 | 1 | 0.27671 | 0.00000 | 0.00000 |
| `finish::tests::typing_on_a_thin_distant_face_rejects_its_extension_before_editing` | 0.000472 | 0.000472 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `finish::tests::use_pick_after_hole_coordinates_arrive_reports_the_chosen_face_in_one_undo` | 0.150264 | 0.059568 | 0.090696 | 6 | 6 | 6 | 0 | 0 | 4 | 0.09140 | 0.00000 | 0.00000 |
| `finish::tests::use_pick_keeps_the_last_edge_driven_hole_centre_after_the_wall_grows` | 0.103851 | 0.002191 | 0.101661 | 6 | 6 | 6 | 0 | 0 | 3 | 0.10297 | 0.00000 | 0.00000 |
| `history::failed_marks::a_failed_row_stays_marked_and_says_its_own_reason_when_the_build_runs_again_with_nothing_changed` | 20.374399 | 16.257266 | 4.117133 | 544 | 0 | 433 | 345 | 91 | 400 | 3.99984 | 1.39231 | 0.00000 |
| `history::lost_picks_tests::a_row_deleted_alone_leaves_each_lost_pick_its_repair` | 5.955812 | 3.664571 | 2.291241 | 242 | 0 | 230 | 153 | 9 | 198 | 2.25370 | 0.23594 | 0.00000 |
| `history::lost_picks_tests::a_row_that_loses_its_pick_tells_its_repair_and_shows_the_button` | 373.751654 | 166.980864 | 206.770790 | 3863 | 0 | 3794 | 2441 | 0 | 3578 | 201.29141 | 4.72622 | 0.00000 |
| `history::tests::a_boss_added_before_a_hole_follows_the_same_face_after_roll_forward_and_thinning` | 0.297088 | 0.005822 | 0.291266 | 12 | 12 | 12 | 0 | 0 | 5 | 0.29317 | 0.00000 | 0.00000 |
| `history::tests::a_history_reply_from_before_an_edit_or_a_change_of_view_cannot_restore_an_old_body` | 0.056962 | 0.056962 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `history::tests::a_late_pick_on_the_previous_top_cannot_be_used_on_the_rolled_back_stock` | 0.058254 | 0.000972 | 0.057282 | 2 | 2 | 2 | 0 | 0 | 2 | 0.05794 | 0.00000 | 0.00000 |
| `history::tests::a_rolled_back_export_refuses_before_preparation_and_when_an_older_export_is_ready` | 0.116089 | 0.058212 | 0.057878 | 1 | 1 | 1 | 0 | 0 | 1 | 0.05709 | 0.00000 | 0.00000 |
| `history::tests::a_selected_hole_gets_its_coordinates_when_its_stock_arrives_from_history` | 0.111539 | 0.056545 | 0.054995 | 4 | 4 | 3 | 0 | 0 | 2 | 0.05561 | 0.00000 | 0.00000 |
| `history::tests::an_offset_datum_history_request_delivers_the_selected_fillets_result` | 1.190530 | 0.000328 | 1.190202 | 5 | 1 | 3 | 0 | 0 | 0 | 1.18955 | 0.00000 | 0.00000 |
| `history::tests::an_open_base_keeps_the_last_picture_and_leaves_successors_waiting_in_either_history_view` | 0.216449 | 0.003346 | 0.213103 | 6 | 6 | 2 | 0 | 0 | 0 | 0.21526 | 0.00000 | 0.00000 |
| `history::tests::changing_parts_removing_the_anchor_or_opening_a_file_ends_rollback` | 0.000047 | 0.000047 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `history::tests::deleting_the_hubs_face_names_the_removal_before_the_lost_bore` | 0.423843 | 0.241735 | 0.182108 | 10 | 3 | 10 | 1 | 0 | 6 | 0.18178 | 0.00001 | 0.00000 |
| `history::tests::deleting_the_hubs_row_names_the_removal_before_the_lost_bore` | 0.461140 | 0.278091 | 0.183049 | 10 | 3 | 10 | 7 | 0 | 10 | 0.18288 | 0.02050 | 0.00000 |
| `history::tests::extrude_cut_wraps_the_moved_stock_that_is_shown_while_rolled_back` | 0.154862 | 0.002297 | 0.152565 | 2 | 2 | 2 | 0 | 0 | 0 | 0.15185 | 0.00000 | 0.00000 |
| `history::tests::imported_stock_is_a_heading_without_a_feature_and_a_later_fillet_is_its_first_row` | 0.000999 | 0.000064 | 0.000936 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `history::tests::refreshing_support_frames_keeps_the_lost_sketch_failed_and_its_extrusion_waiting` | 0.009633 | 0.000973 | 0.008660 | 6 | 6 | 6 | 0 | 0 | 3 | 0.00901 | 0.00000 | 0.00000 |
| `history::tests::rollback_excludes_a_cuts_tool_and_the_tools_of_its_successors_from_measurement` | 1.432527 | 0.003445 | 1.429082 | 3 | 3 | 3 | 0 | 0 | 2 | 1.43189 | 0.00000 | 0.00000 |
| `history::tests::rolled_back_booleans_insert_at_the_shown_stock_and_keep_the_tool_in_place` | 0.023436 | 0.001115 | 0.022321 | 3 | 3 | 3 | 0 | 0 | 0 | 0.02261 | 0.00000 | 0.00000 |
| `history::tests::rolling_back_or_forward_changes_only_the_view_and_keeps_other_parts_visible` | 0.000155 | 0.000155 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `history::tests::selecting_a_part_heading_and_another_parts_feature_deletes_each_at_its_own_scope` | 0.055118 | 0.055118 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `history::tests::selecting_an_excluded_tool_requests_no_geometry` | 0.054487 | 0.053410 | 0.001077 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `history::tests::successive_build_reports_replace_the_detail_and_a_new_selection_ends_the_edit_receipt` | 0.053768 | 0.053768 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `history::tests::suppressing_the_hub_names_the_suppression_before_the_lost_bore` | 0.469284 | 0.276124 | 0.193160 | 10 | 3 | 9 | 1 | 0 | 9 | 0.19297 | 0.00000 | 0.00000 |
| `history::tests::the_panel_has_no_fields_for_a_rolled_back_tool` | 0.054931 | 0.053988 | 0.000943 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `history::tests::the_part_heading_precedes_its_flat_history_and_the_bar_precedes_the_anchor` | 0.000036 | 0.000036 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `history::tests::the_sketch_and_cutter_keep_their_world_placement_under_a_rotated_translated_feature` | 0.116067 | 0.002940 | 0.113127 | 10 | 10 | 10 | 0 | 0 | 7 | 0.11028 | 0.00000 | 0.00000 |
| `import::a_renamed_native_file_keeps_the_lease_on_the_bytes_open_read` | 0.002906 | 0.002906 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `import::open_and_cli_dispatch_on_the_contents_in_both_directions` | 0.233388 | 0.228521 | 0.004867 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00323 |
| `import::tests::import_panel_replies_keep_prior_edits_and_save_a_self_contained_native_document` | 0.083034 | 0.079890 | 0.003144 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.01245 |
| `inspect_view::choosing_another_command_ends_the_section_face_pick_before_the_next_canvas_click` | 0.061496 | 0.061496 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `inspect_view::tests::display_switches_during_sketching_without_changing_revision_or_history` | 0.000060 | 0.000060 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `inspect_view::tests::on_face_sets_an_oblique_section_without_changing_the_document_or_its_history` | 0.062406 | 0.060377 | 0.002029 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00207 | 0.00000 | 0.00000 |
| `inspect_view::tests::on_face_waits_for_a_flat_face_after_a_miss_and_escape_restores_the_cut` | 0.058978 | 0.058978 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `inspect_view::tests::section_changes_leave_revision_and_both_history_stacks_alone` | 0.000037 | 0.000037 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `inspect_view::tests::section_fields_accept_named_planes_and_finite_offsets_and_refuse_other_values` | 0.000015 | 0.000015 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `inspect_view::tests::section_survives_edits_and_toggles_and_is_suspended_while_a_sketch_is_open` | 0.002386 | 0.000327 | 0.002059 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00215 | 0.00000 | 0.00000 |
| `inspect_view::tests::the_display_buttons_latch_one_mode_and_keep_the_mode_selected_in_a_sketch` | 0.056062 | 0.056062 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `inspect_view::tests::the_first_section_cuts_towards_front_through_the_shown_bodies` | 0.005895 | 0.000361 | 0.005534 | 3 | 3 | 3 | 0 | 0 | 3 | 0.00556 | 0.00000 | 0.00000 |
| `inspect_view::tests::the_section_button_and_fields_edit_the_view_and_restore_refused_or_cancelled_text` | 0.055359 | 0.055359 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `inspect_view::tests::the_section_is_world_aligned_and_flip_leaves_its_point_in_place` | 0.000017 | 0.000017 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `mass_properties::a_build_status_or_long_mass_readout_cannot_move_the_position_field` | 0.060974 | 0.057019 | 0.003955 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00181 | 0.00000 | 0.00000 |
| `mass_properties::a_combination_shows_which_density_its_mass_uses_in_both_orders` | 0.113181 | 0.104047 | 0.009134 | 2 | 2 | 2 | 0 | 0 | 0 | 0.00926 | 0.00000 | 0.00000 |
| `mass_properties::a_feature_inside_a_part_takes_its_mass_area_and_centre_from_the_body_its_volume_is_read_from` | 0.020465 | 0.000302 | 0.020163 | 1 | 1 | 1 | 0 | 0 | 0 | 0.02016 | 0.00000 | 0.00000 |
| `mass_properties::a_parts_density_stays_in_the_panel_and_the_status_answers_the_last_thing_done` | 0.082193 | 0.000774 | 0.081418 | 4 | 4 | 4 | 0 | 0 | 0 | 0.08147 | 0.00000 | 0.00000 |
| `mass_properties::a_settled_approximate_body_names_the_obstacle_on_its_measure_block` | 0.032289 | 0.032289 | 0.000000 | 1 | 1 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `mass_properties::an_approximation_with_parentheses_keeps_the_numbers_and_its_full_reason` | 0.052093 | 0.052093 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `mass_properties::cut_and_intersect_report_mixed_density_and_equal_inputs_keep_the_usual_status` | 0.000160 | 0.000160 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `mass_properties::every_number_of_a_body_of_triangles_says_about_and_all_come_from_one_body` | 0.028546 | 0.028546 | 0.000000 | 1 | 1 | 0 | 0 | 0 | 0 | 0.00001 | 0.00000 | 0.00000 |
| `mass_properties::fallback_primitive_properties_label_triangle_estimates` | 0.000974 | 0.000974 | 0.000000 | 1 | 1 | 0 | 0 | 0 | 0 | 0.00001 | 0.00000 | 0.00000 |
| `mass_properties::measured_volume_and_density_give_grams_and_then_kilograms` | 0.002007 | 0.000141 | 0.001866 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00189 | 0.00000 | 0.00000 |
| `mass_properties::tests::a_translated_box_keeps_the_original_measure_line_and_reports_mass_on_its_own_line` | 0.055365 | 0.053478 | 0.001887 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00191 | 0.00000 | 0.00000 |
| `mass_properties::tests::rotating_a_built_body_moves_its_reported_centre_and_keeps_its_original_measure_line` | 0.057484 | 0.053550 | 0.003934 | 1 | 1 | 1 | 0 | 0 | 0 | 0.00396 | 0.00000 | 0.00000 |
| `mass_properties::tests::selecting_a_nested_primitive_builds_its_area_and_uses_its_ancestors_current_placement` | 0.055233 | 0.053429 | 0.001803 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00182 | 0.00000 | 0.00000 |
| `mass_properties::tests::the_mass_note_is_hidden_until_the_current_body_mesh_is_ready` | 0.057589 | 0.053951 | 0.003638 | 2 | 2 | 2 | 0 | 0 | 1 | 0.00368 | 0.00000 | 0.00000 |
| `mass_properties::tests::the_properties_panel_scrolls_both_measurement_lines_and_the_fields_below_them` | 0.060413 | 0.056881 | 0.003532 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00183 | 0.00000 | 0.00000 |
| `mass_properties::the_retry_row_covers_a_missing_preview_and_clears_when_exact_arrives` | 0.001872 | 0.000196 | 0.001675 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00169 | 0.00000 | 0.00000 |
| `mass_properties::the_size_readout_preserves_fractional_millimetres_on_large_parts_and_every_axis_on_small_ones` | 0.026136 | 0.024536 | 0.001599 | 2 | 2 | 1 | 0 | 0 | 0 | 0.00162 | 0.00000 | 0.00000 |
| `mass_properties::the_volume_the_window_writes_for_a_body_of_triangles_is_true_to_its_last_digit` | 177.141690 | 177.141690 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `mass_properties::the_volume_the_window_writes_is_true_to_its_last_digit` | 2.104318 | 0.019372 | 2.084945 | 8 | 8 | 8 | 0 | 0 | 0 | 2.10079 | 0.00000 | 0.00000 |
| `measurement::geometry::tests::straight_edges_report_parallel_distance_or_angle_and_shortest_distance` | 0.000042 | 0.000042 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `measurement::tests::a_bracket_reports_the_bore_axis_spacing_and_the_distance_to_its_top_edge_and_end` | 0.155303 | 0.002169 | 0.153133 | 1 | 1 | 1 | 0 | 0 | 0 | 0.15447 | 0.00000 | 0.00000 |
| `measurement::tests::a_mirrored_hole_is_named_as_the_mirrors_copy` | 0.202668 | 0.002246 | 0.200422 | 2 | 2 | 2 | 0 | 0 | 1 | 0.20187 | 0.00000 | 0.00000 |
| `measurement::tests::a_patterned_hole_is_named_as_its_copy_in_the_status_and_in_measure` | 0.338319 | 0.003198 | 0.335122 | 2 | 2 | 2 | 0 | 0 | 1 | 0.33743 | 0.00000 | 0.00000 |
| `measurement::tests::a_point_and_its_face_on_rolled_back_stock_use_the_position_of_the_body_shown` | 0.074396 | 0.072187 | 0.002209 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00223 | 0.00000 | 0.00000 |
| `measurement::tests::a_point_to_a_flat_face_uses_the_projection_inside_and_clamps_outside` | 0.002650 | 0.000219 | 0.002431 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00247 | 0.00000 | 0.00000 |
| `measurement::tests::a_point_to_a_straight_edge_uses_the_perpendicular_distance_and_marks_the_edge_length_on_first_pick` | 0.002062 | 0.000141 | 0.001921 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00195 | 0.00000 | 0.00000 |
| `measurement::tests::a_section_cap_point_survives_only_while_its_section_still_contains_material` | 0.038132 | 0.000464 | 0.037668 | 2 | 2 | 2 | 0 | 0 | 1 | 0.03775 | 0.00000 | 0.00000 |
| `measurement::tests::axis_outside_a_slab_and_edge_on_its_face_use_the_bounded_face_in_both_orders` | 0.045920 | 0.000707 | 0.045213 | 3 | 3 | 3 | 0 | 0 | 2 | 0.04546 | 0.00000 | 0.00000 |
| `measurement::tests::distance_to_a_faceted_curved_surface_is_labelled_in_the_status_and_guide` | 0.036561 | 0.036561 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `measurement::tests::feature_replies_preserve_a_newer_measure_readout_and_section_edit` | 2.105311 | 1.839486 | 0.265825 | 12 | 6 | 12 | 1 | 0 | 12 | 0.02937 | 0.00294 | 0.00000 |
| `measurement::tests::fit_keeps_a_measurement_until_the_document_changes` | 0.071276 | 0.067265 | 0.004012 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00415 | 0.00000 | 0.00000 |
| `measurement::tests::leaving_measure_or_clearing_it_drops_both_picks_and_preserves_document_and_selection` | 0.000059 | 0.000059 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `measurement::tests::machined_part::an_oblique_drill_on_the_housing_reports_its_elliptical_rim_as_a_curve` | 4.110446 | 0.041031 | 4.069415 | 6 | 6 | 6 | 0 | 0 | 2 | 4.08214 | 0.00000 | 0.00000 |
| `measurement::tests::machined_part::machined_axes_on_a_pattern_a_mirror_and_a_boss_measure_between_their_centrelines` | 1.512511 | 0.022415 | 1.490096 | 3 | 3 | 3 | 0 | 0 | 3 | 1.49440 | 0.00000 | 0.00000 |
| `measurement::tests::machined_part::shell_counterbores_and_mirrored_holes_show_the_bounded_distances_angles_and_sizes` | 4.917732 | 0.227206 | 4.690526 | 6 | 6 | 6 | 0 | 0 | 5 | 4.70455 | 0.00000 | 0.00000 |
| `measurement::tests::measure_consumes_viewport_picks_escape_and_tool_changes_and_is_refused_in_a_sketch` | 0.072126 | 0.069445 | 0.002682 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00241 | 0.00000 | 0.00000 |
| `measurement::tests::measuring_down_a_bore_to_the_surrounding_face_uses_its_true_circle` | 0.086580 | 0.001516 | 0.085064 | 1 | 1 | 1 | 0 | 0 | 0 | 0.08574 | 0.00000 | 0.00000 |
| `measurement::tests::measuring_the_visible_cap_during_an_offset_change_survives_exact_replacement` | 0.069690 | 0.067609 | 0.002081 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00201 | 0.00000 | 0.00000 |
| `measurement::tests::oblique_faces_report_the_angle_between_their_normals_and_no_parallel_gap` | 0.004086 | 0.000331 | 0.003755 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00382 | 0.00000 | 0.00000 |
| `measurement::tests::only_replacing_a_measured_body_clears_the_preview_rim_and_explains_why` | 0.061822 | 0.001863 | 0.059960 | 2 | 2 | 2 | 0 | 0 | 0 | 0.06042 | 0.00000 | 0.00000 |
| `measurement::tests::overlapping_coplanar_faces_touch_regardless_of_where_each_was_clicked` | 0.004420 | 0.000341 | 0.004079 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00412 | 0.00000 | 0.00000 |
| `measurement::tests::placed_faces_measure_their_gap_and_angle_independently_of_click_locations` | 0.004365 | 0.000300 | 0.004064 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00407 | 0.00000 | 0.00000 |
| `measurement::tests::replacing_a_curved_face_also_invalidates_its_measured_surface_point` | 0.047329 | 0.004759 | 0.042571 | 2 | 2 | 2 | 0 | 0 | 2 | 0.04542 | 0.00000 | 0.00000 |
| `measurement::tests::the_first_click_prompts_for_the_second_the_second_measures_and_the_third_restarts` | 0.000031 | 0.000031 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `measurement::tests::the_overlay_joins_the_two_world_points_with_a_distance_label_at_the_midpoint` | 0.000021 | 0.000021 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `measurement::tests::the_same_two_rim_picks_are_remeasured_on_the_exact_cylinder` | 0.032642 | 0.001654 | 0.030988 | 1 | 1 | 1 | 0 | 0 | 1 | 0.03120 | 0.00000 | 0.00000 |
| `object_list::a_ten_level_tree_leaves_room_for_names_and_keeps_depths_distinct` | 0.000016 | 0.000016 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `part_sketch::tests::a_centre_rectangle_keeps_each_reported_part_snap_on_the_point_that_was_clicked` | 0.021388 | 0.003004 | 0.018384 | 13 | 13 | 13 | 0 | 0 | 11 | 0.01919 | 0.00000 | 0.00000 |
| `part_sketch::tests::a_dimension_click_on_a_referenced_part_edge_alone_adds_a_reference_that_drives_nothing` | 0.005364 | 0.000829 | 0.004535 | 3 | 3 | 3 | 0 | 0 | 2 | 0.00474 | 0.00000 | 0.00000 |
| `part_sketch::tests::a_drawn_circle_over_its_support_rim_can_be_picked_for_a_driving_diameter` | 0.038303 | 0.000794 | 0.037509 | 1 | 1 | 1 | 0 | 0 | 1 | 0.03779 | 0.00000 | 0.00000 |
| `part_sketch::tests::a_projected_edge_snap_keeps_grid_positions_already_on_that_edge` | 0.002636 | 0.000396 | 0.002240 | 1 | 1 | 1 | 0 | 0 | 0 | 0.00239 | 0.00000 | 0.00000 |
| `part_sketch::tests::a_rectangle_snapped_to_a_round_centre_follows_the_rim_in_both_coordinates` | 0.046357 | 0.002484 | 0.043873 | 3 | 3 | 3 | 0 | 0 | 1 | 0.04528 | 0.00000 | 0.00000 |
| `part_sketch::tests::an_inferred_horizontal_line_keeps_both_part_snaps_and_alt_keeps_the_next_end_free` | 0.002886 | 0.000678 | 0.002208 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00238 | 0.00000 | 0.00000 |
| `part_sketch::tests::command_first_dimension_takes_the_origin_over_a_support_face_and_then_a_named_edge` | 0.002628 | 0.000504 | 0.002124 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00227 | 0.00000 | 0.00000 |
| `part_sketch::tests::command_first_round_edges_make_one_reference_between_centres_and_still_measure_a_single_rim` | 0.160676 | 0.002293 | 0.158382 | 1 | 1 | 1 | 0 | 0 | 0 | 0.15950 | 0.00000 | 0.00000 |
| `part_sketch::tests::dimension_click_pairs_parallel_support_edges_and_keeps_a_live_reference_gap` | 0.006289 | 0.001269 | 0.005020 | 3 | 3 | 3 | 0 | 0 | 2 | 0.00533 | 0.00000 | 0.00000 |
| `part_sketch::tests::every_tool_whose_first_click_says_snapped_to_the_part_keeps_that_point_on_the_corner` | 0.027317 | 0.004218 | 0.023098 | 15 | 15 | 15 | 0 | 0 | 15 | 0.02410 | 0.00000 | 0.00000 |
| `part_sketch::tests::overlapping_rims_of_a_neighbouring_boss_pick_its_visible_top_in_either_enumeration_order` | 0.038648 | 0.000702 | 0.037946 | 1 | 1 | 1 | 0 | 0 | 0 | 0.03834 | 0.00000 | 0.00000 |
| `part_sketch::tests::replacing_one_snapped_centre_leaves_the_other_on_its_edge_and_undo_restores_both` | 0.003624 | 0.001319 | 0.002305 | 3 | 3 | 3 | 0 | 0 | 3 | 0.00271 | 0.00000 | 0.00000 |
| `part_sketch::tests::rounding_the_other_end_keeps_a_snapped_corner_and_rounding_its_own_end_reports_it_gone` | 0.033170 | 0.002038 | 0.031132 | 5 | 5 | 5 | 0 | 0 | 3 | 0.03197 | 0.00000 | 0.00000 |
| `parts::a_click_on_the_displayed_body_survives_the_edit_rebuild_and_hole_explains_the_wait` | 0.073651 | 0.069263 | 0.004388 | 2 | 2 | 2 | 0 | 0 | 1 | 0.00463 | 0.00000 | 0.00000 |
| `parts::a_completed_refinement_waits_for_release_before_changing_the_drag_pivot_or_mesh` | 0.101230 | 0.065236 | 0.035994 | 1 | 0 | 1 | 0 | 0 | 0 | 0.03432 | 0.00000 | 0.00000 |
| `parts::a_face_that_disappears_does_not_rebind_to_a_distant_surface` | 0.000205 | 0.000205 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `parts::a_flange_names_the_bore_bolt_walls_rims_and_top_by_what_made_them` | 1.187709 | 0.080892 | 1.106816 | 3 | 3 | 3 | 0 | 0 | 0 | 1.10723 | 0.00000 | 0.00000 |
| `parts::a_point_pick_on_two_indistinguishable_copies_survives_a_replacement` | 0.008217 | 0.000604 | 0.007613 | 1 | 1 | 1 | 0 | 0 | 0 | 0.00790 | 0.00000 | 0.00000 |
| `parts::clearing_the_last_part_only_allows_all_edges_after_an_explicit_body_pick` | 0.068947 | 0.066975 | 0.001972 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00203 | 0.00000 | 0.00000 |
| `parts::delete_picks::deleting_a_blend_under_a_hole_keeps_the_hole_on_the_original_stock` | 2.712111 | 0.006405 | 2.705705 | 1 | 1 | 1 | 0 | 0 | 0 | 2.71127 | 0.00000 | 0.00000 |
| `parts::delete_picks::deleting_a_picked_plate_face_keeps_the_boss_and_deleting_the_boss_face_removes_the_union` | 0.115236 | 0.001668 | 0.113567 | 1 | 1 | 1 | 0 | 0 | 0 | 0.11468 | 0.00000 | 0.00000 |
| `parts::delete_picks::named_picks_select_both_features_and_unresolved_picks_leave_the_document_untouched` | 0.221599 | 0.006820 | 0.214779 | 2 | 2 | 2 | 0 | 0 | 1 | 0.21650 | 0.00000 | 0.00000 |
| `parts::delete_picks::selecting_a_ribs_row_lights_the_rib_and_not_the_base` | 0.213434 | 0.005803 | 0.207631 | 5 | 5 | 5 | 0 | 0 | 1 | 0.21150 | 0.00000 | 0.00000 |
| `parts::delete_picks::stock_and_added_faces_light_their_rows_in_both_directions_without_becoming_command_picks` | 0.115032 | 0.001485 | 0.113547 | 1 | 1 | 1 | 0 | 0 | 1 | 0.11454 | 0.00000 | 0.00000 |
| `parts::delete_picks::the_rim_and_wall_of_a_named_hole_delete_one_hole_and_a_plain_mesh_box_still_deletes` | 0.078666 | 0.001323 | 0.077343 | 1 | 1 | 1 | 0 | 0 | 0 | 0.07807 | 0.00000 | 0.00000 |
| `parts::replacements::a_lost_bracket_pick_cannot_round_the_whole_body` | 1.583565 | 0.144638 | 1.438927 | 1 | 1 | 1 | 0 | 0 | 1 | 1.44723 | 0.00000 | 0.00000 |
| `parts::replacements::adjoining_preview_parts_that_become_one_are_counted_and_toggled_once` | 0.036566 | 0.006757 | 0.029810 | 1 | 1 | 1 | 0 | 0 | 0 | 0.03012 | 0.00000 | 0.00000 |
| `parts::tests::a_face_and_rim_picked_on_the_preview_survive_the_swap_to_true_topology` | 0.039008 | 0.001727 | 0.037281 | 1 | 1 | 1 | 0 | 0 | 1 | 0.03754 | 0.00000 | 0.00000 |
| `parts::tests::clicks_replace_shift_toggles_individual_parts_and_empty_space_clears_them` | 0.004545 | 0.000366 | 0.004179 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00427 | 0.00000 | 0.00000 |
| `parts::tests::select_enables_part_picking_only_outside_the_editor_and_passes_the_engine_maps` | 0.002238 | 0.000144 | 0.002094 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00213 | 0.00000 | 0.00000 |
| `parts::tests::selection_changes_and_rebuilds_prune_only_the_affected_bodys_parts` | 0.007476 | 0.000531 | 0.006945 | 3 | 3 | 3 | 0 | 0 | 2 | 0.00703 | 0.00000 | 0.00000 |
| `parts::tests::selection_status_gains_the_exact_face_name_only_while_that_pick_is_still_shown` | 0.150816 | 0.144965 | 0.005851 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00603 | 0.00000 | 0.00000 |
| `parts::tests::the_status_explains_a_picked_part_and_the_note_sums_its_measurements` | 0.002401 | 0.000189 | 0.002212 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00226 | 0.00000 | 0.00000 |
| `parts::triangle_picks_label_each_approximate_length_area_and_mixed_total` | 0.044094 | 0.001747 | 0.042347 | 1 | 1 | 1 | 0 | 0 | 1 | 0.04263 | 0.00000 | 0.00000 |
| `parts::trimming_one_end_of_a_unique_edge_preserves_the_pick_on_what_is_left` | 0.010812 | 0.000696 | 0.010115 | 2 | 2 | 2 | 0 | 0 | 0 | 0.01047 | 0.00000 | 0.00000 |
| `patterns::tests::a_boss_mirror_warns_about_a_redundant_or_loose_copy_and_keeps_the_part_geometry` | 0.081006 | 0.003977 | 0.077029 | 10 | 10 | 10 | 0 | 0 | 6 | 0.07851 | 0.00000 | 0.00000 |
| `patterns::tests::a_centered_rectangular_box_still_rotates_about_y_and_gets_the_on_axis_notice` | 0.145074 | 0.001025 | 0.144048 | 2 | 2 | 2 | 0 | 0 | 1 | 0.14422 | 0.00000 | 0.00000 |
| `patterns::tests::a_circular_hole_notice_follows_the_resolved_bores_in_both_directions` | 1.252005 | 0.009436 | 1.242569 | 10 | 10 | 10 | 0 | 0 | 2 | 1.24936 | 0.00000 | 0.00000 |
| `patterns::tests::a_cylinder_centered_on_the_axis_gets_a_pattern_and_a_notice_about_the_copies` | 0.480077 | 0.001962 | 0.478115 | 2 | 2 | 2 | 0 | 0 | 0 | 0.47948 | 0.00000 | 0.00000 |
| `patterns::tests::a_face_waits_for_its_feature_owner_while_the_extrude_row_can_repeat_at_once` | 0.046854 | 0.001712 | 0.045143 | 3 | 3 | 3 | 0 | 0 | 1 | 0.04615 | 0.00000 | 0.00000 |
| `patterns::tests::a_file_with_a_feature_mode_pattern_of_an_ordinary_body_builds_a_named_failure` | 0.000152 | 0.000152 | 0.000000 | 1 | 1 | 0 | 0 | 0 | 0 | 0.00001 | 0.00000 | 0.00000 |
| `patterns::tests::a_hole_near_either_end_starts_a_row_inward_even_on_a_side_face` | 0.106728 | 0.047600 | 0.059128 | 3 | 3 | 3 | 0 | 0 | 2 | 0.00956 | 0.00000 | 0.00000 |
| `patterns::tests::a_hole_starts_as_a_feature_after_quarter_turns_and_on_either_side_of_the_plane` | 1.160178 | 0.039538 | 1.120639 | 72 | 72 | 72 | 0 | 0 | 31 | 1.14837 | 0.00000 | 0.00000 |
| `patterns::tests::a_hole_with_a_fillet_after_it_is_repeated_where_it_stands_and_the_fillet_stays` | 2.617960 | 0.027234 | 2.590726 | 21 | 21 | 21 | 0 | 0 | 11 | 2.61103 | 0.00000 | 0.00000 |
| `patterns::tests::a_hole_with_features_after_it_repeats_along_a_picked_edge_axis_or_face` | 6.535954 | 0.729152 | 5.806802 | 37 | 37 | 37 | 0 | 0 | 12 | 5.73084 | 0.00000 | 0.00000 |
| `patterns::tests::a_linear_row_of_a_reopened_named_hole_can_start_before_panel_coordinates_arrive` | 0.046262 | 0.022312 | 0.023951 | 4 | 4 | 4 | 0 | 0 | 2 | 0.00600 | 0.00000 | 0.00000 |
| `patterns::tests::a_mirrored_rib_says_when_its_copy_stands_loose_or_adds_nothing` | 0.120192 | 0.004827 | 0.115365 | 6 | 6 | 6 | 0 | 0 | 1 | 0.11773 | 0.00000 | 0.00000 |
| `patterns::tests::a_nested_repeat_names_the_root_and_its_source_without_naming_an_internal_body` | 0.634395 | 0.005331 | 0.629064 | 5 | 5 | 5 | 0 | 0 | 2 | 0.63301 | 0.00000 | 0.00000 |
| `patterns::tests::a_new_hole_row_names_the_plate_and_explains_the_whole_body_switch` | 0.429167 | 0.003602 | 0.425565 | 3 | 3 | 3 | 0 | 0 | 1 | 0.42809 | 0.00000 | 0.00000 |
| `patterns::tests::a_partial_feature_row_keeps_the_placed_seed_on_redo_and_reopen` | 0.333832 | 0.005935 | 0.327897 | 14 | 14 | 14 | 0 | 0 | 9 | 0.33148 | 0.00000 | 0.00000 |
| `patterns::tests::a_partial_first_row_keeps_the_placed_seed_and_explains_the_mode_switch` | 0.147615 | 0.001774 | 0.145841 | 3 | 3 | 3 | 0 | 0 | 1 | 0.14676 | 0.00000 | 0.00000 |
| `patterns::tests::a_repeat_inserted_inside_a_part_leaves_no_preview_standing_for_its_body` | 0.913820 | 0.004778 | 0.909042 | 15 | 15 | 15 | 0 | 0 | 11 | 0.91071 | 0.00000 | 0.00000 |
| `patterns::tests::a_repeat_of_a_hole_with_a_feature_after_it_can_itself_be_repeated` | 0.637254 | 0.005201 | 0.632053 | 5 | 5 | 5 | 0 | 0 | 2 | 0.63584 | 0.00000 | 0.00000 |
| `patterns::tests::a_repeat_on_a_part_already_in_two_pieces_warns_only_of_a_piece_it_adds` | 0.188117 | 0.009322 | 0.178794 | 12 | 12 | 12 | 0 | 0 | 7 | 0.18311 | 0.00000 | 0.00000 |
| `patterns::tests::a_row_of_cuts_reports_a_copy_that_misses_even_if_another_copy_cuts` | 0.031762 | 0.001295 | 0.030467 | 1 | 1 | 1 | 0 | 0 | 0 | 0.03090 | 0.00000 | 0.00000 |
| `patterns::tests::a_row_of_revolve_cuts_says_how_many_grooves_cut` | 1.007825 | 0.008059 | 0.999767 | 2 | 2 | 2 | 0 | 0 | 0 | 1.00620 | 0.00000 | 0.00000 |
| `patterns::tests::a_row_whose_edge_ends_elsewhere_says_so_on_its_row_and_in_its_notice` | 2.576773 | 0.050010 | 2.526763 | 34 | 34 | 34 | 0 | 0 | 16 | 2.56062 | 0.00000 | 0.00000 |
| `patterns::tests::a_second_press_while_a_mirror_is_built_waits_and_does_not_cancel_it` | 0.443422 | 0.116474 | 0.326948 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `patterns::tests::a_valid_spacing_that_the_engine_cannot_build_marks_the_pattern_failed_and_keeps_the_last_good_body` | 16.345778 | 0.022973 | 16.322805 | 14 | 14 | 11 | 0 | 0 | 8 | 16.29076 | 0.00000 | 0.00000 |
| `patterns::tests::all_three_repetitions_insert_below_the_anchor_and_keep_their_world_axes` | 1.568469 | 0.012312 | 1.556156 | 9 | 9 | 9 | 0 | 0 | 4 | 1.56491 | 0.00000 | 0.00000 |
| `patterns::tests::both_delete_commands_name_the_repeating_mirror_even_after_it_is_renamed` | 0.000085 | 0.000085 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `patterns::tests::building_a_clean_row_cannot_change_the_bytes_that_save_will_write` | 0.346682 | 0.002710 | 0.343972 | 2 | 2 | 2 | 0 | 0 | 1 | 0.34589 | 0.00000 | 0.00000 |
| `patterns::tests::circular_axis::a_body_and_a_circular_cut_cannot_turn_about_their_own_axis` | 0.275718 | 0.152858 | 0.122860 | 2 | 2 | 2 | 0 | 0 | 0 | 0.12401 | 0.00000 | 0.00010 |
| `patterns::tests::circular_axis::coincident_hole_axes_are_refused_before_or_after_the_question` | 0.739245 | 0.572138 | 0.167107 | 1 | 1 | 1 | 0 | 0 | 0 | 0.14834 | 0.00000 | 0.00106 |
| `patterns::tests::circular_axis::designers_bushing_keeps_its_saved_axis_and_a_new_bolt_circle_waits_for_the_bore` | 23.189318 | 2.543037 | 20.646281 | 54 | 26 | 54 | 3 | 0 | 34 | 19.47245 | 0.00008 | 2.35943 |
| `patterns::tests::circular_axis::every_seed_on_every_plane_builds_only_about_its_given_axis` | 240.584133 | 52.898524 | 187.685609 | 1295 | 1072 | 1269 | 74 | 0 | 972 | 162.73880 | 5.88747 | 35.35492 |
| `patterns::tests::circular_axis::reference_kinds::a_repeat_of_a_picked_pair_on_the_turned_bushing_repeats_the_pair` | 20.806979 | 0.138420 | 20.668559 | 26 | 26 | 26 | 0 | 0 | 18 | 17.95001 | 0.00000 | 0.00000 |
| `patterns::tests::circular_axis::reference_kinds::a_second_pattern_of_the_turned_bushing_keeps_both_first_drills` | 8.750279 | 0.066365 | 8.683914 | 14 | 14 | 14 | 0 | 0 | 11 | 8.72787 | 0.00000 | 0.00000 |
| `patterns::tests::circular_axis::reference_kinds::round_surfaces_and_trim_edges_only_supply_the_axis_they_have` | 88.952513 | 13.114771 | 75.837741 | 206 | 92 | 204 | 61 | 0 | 173 | 74.99722 | 7.92140 | 12.08647 |
| `patterns::tests::circular_axis::two_references_ask_for_one_axis_and_the_next_click_finishes` | 0.705113 | 0.108803 | 0.596310 | 6 | 6 | 6 | 0 | 0 | 5 | 0.56225 | 0.00000 | 0.02908 |
| `patterns::tests::circular_copies_of_a_centred_cut_explain_that_no_more_material_is_removed` | 0.499996 | 0.002402 | 0.497594 | 2 | 2 | 2 | 0 | 0 | 0 | 0.49914 | 0.00000 | 0.00000 |
| `patterns::tests::circular_copy_whose_written_angle_is_a_full_turn_has_a_number` | 0.060018 | 0.001348 | 0.058670 | 2 | 2 | 2 | 0 | 0 | 0 | 0.05947 | 0.00000 | 0.00000 |
| `patterns::tests::circular_copy_whose_written_angle_is_zero_has_a_number` | 0.057330 | 0.001351 | 0.055980 | 2 | 2 | 2 | 0 | 0 | 1 | 0.05681 | 0.00000 | 0.00000 |
| `patterns::tests::coincident_circular_feature_copies_explain_why_they_add_no_bores` | 0.747102 | 0.007386 | 0.739715 | 6 | 6 | 6 | 0 | 0 | 2 | 0.74461 | 0.00000 | 0.00000 |
| `patterns::tests::converted_angles_and_fractional_lengths_use_the_field_precision_in_status` | 0.000048 | 0.000048 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `patterns::tests::copies_that_land_where_an_earlier_one_has_cut_are_named_in_the_panel` | 0.180368 | 0.002780 | 0.177588 | 2 | 2 | 2 | 0 | 0 | 0 | 0.17941 | 0.00000 | 0.00000 |
| `patterns::tests::each_command_requires_exactly_one_root_body_and_blocks_sketch_mode` | 0.000113 | 0.000113 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `patterns::tests::each_command_selects_its_new_feature_in_one_undo_step_and_keeps_the_source_placement` | 1.408898 | 0.012048 | 1.396850 | 5 | 5 | 5 | 0 | 0 | 1 | 1.40592 | 0.00000 | 0.00000 |
| `patterns::tests::each_feature_can_be_suppressed_enabled_and_removed_with_the_same_history_as_finishing` | 0.101039 | 0.003398 | 0.097641 | 8 | 8 | 8 | 0 | 0 | 4 | 0.09897 | 0.00000 | 0.00000 |
| `patterns::tests::every_pattern_and_mirror_field_shows_the_applied_value_and_explains_refusals` | 1.697461 | 0.011549 | 1.685911 | 5 | 5 | 5 | 0 | 0 | 2 | 1.69498 | 0.00000 | 0.00000 |
| `patterns::tests::every_row_that_repeats_in_place_is_taken_with_its_part_and_a_picked_reference` | 0.134190 | 0.002189 | 0.132001 | 1 | 1 | 1 | 0 | 0 | 1 | 0.13315 | 0.00000 | 0.00000 |
| `patterns::tests::failed_creation_returns_the_engine_error_without_changing_history_or_selection` | 0.009274 | 0.000759 | 0.008514 | 3 | 3 | 0 | 0 | 0 | 0 | 0.00850 | 0.00000 | 0.00000 |
| `patterns::tests::mirror_repeats_every_hole_of_a_selected_row_even_when_its_plate_sits_to_one_side` | 1.638199 | 0.016928 | 1.621271 | 16 | 16 | 16 | 0 | 0 | 11 | 1.63277 | 0.00000 | 0.00000 |
| `patterns::tests::mirror_without_a_plane_waits_without_changing_the_document` | 0.068838 | 0.068374 | 0.000463 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `patterns::tests::mirrored_and_linear_feature_copies_that_miss_the_stock_or_add_nothing_say_so` | 0.393370 | 0.018608 | 0.374762 | 6 | 6 | 2 | 0 | 0 | 0 | 0.37518 | 0.00000 | 0.00000 |
| `patterns::tests::mirroring_the_rolled_stock_on_a_construction_plane_uses_its_surviving_body` | 0.078154 | 0.002671 | 0.075483 | 8 | 8 | 6 | 0 | 0 | 4 | 0.07608 | 0.00000 | 0.00000 |
| `patterns::tests::older_jobs_or_jobs_for_a_changed_document_or_selection_cannot_create_a_feature` | 0.012239 | 0.000526 | 0.011713 | 3 | 3 | 3 | 0 | 0 | 2 | 0.01182 | 0.00000 | 0.00000 |
| `patterns::tests::patterns_and_mirrors_reopen_duplicate_and_export_through_the_existing_app_paths` | 3.655538 | 0.149793 | 3.505745 | 11 | 11 | 11 | 0 | 0 | 4 | 3.48531 | 0.00000 | 0.01534 |
| `patterns::tests::picked_mirrors_and_circular_axes_use_the_recovered_body_visible_at_rollback` | 2.033565 | 0.465407 | 1.568157 | 28 | 28 | 24 | 0 | 0 | 16 | 0.92180 | 0.00000 | 0.00000 |
| `patterns::tests::refusal_at_the_feature_build_stage_leaves_no_pattern_after_a_successful_source_build` | 0.002416 | 0.000228 | 0.002189 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00221 | 0.00000 | 0.00000 |
| `patterns::tests::removing_a_repeated_feature_is_refused_by_name_without_retargeting_the_row` | 0.077722 | 0.001957 | 0.075765 | 4 | 4 | 4 | 0 | 0 | 1 | 0.07686 | 0.00000 | 0.00000 |
| `patterns::tests::reopening_an_edited_partial_row_restores_its_seed_and_count` | 0.025009 | 0.025009 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `patterns::tests::repeated_cuts_and_unions_can_be_suppressed_and_their_removal_names_the_pattern` | 0.006286 | 0.000502 | 0.005784 | 4 | 4 | 4 | 0 | 0 | 3 | 0.00592 | 0.00000 | 0.00000 |
| `patterns::tests::source_timing::a_batch_of_checked_rows_reports_each_rows_measurement_once` | 2.129091 | 0.782681 | 1.346410 | 68 | 68 | 68 | 0 | 0 | 58 | 0.95130 | 0.00000 | 0.00000 |
| `patterns::tests::source_timing::a_command_on_a_hole_row_has_one_saved_result_at_every_display_stage` | 3.723519 | 1.191078 | 2.532441 | 183 | 183 | 183 | 0 | 0 | 178 | 1.33072 | 0.00000 | 0.00000 |
| `patterns::tests::source_timing::a_mirror_on_a_face_supported_plane_repeats_the_partial_rows_nominal_drills` | 0.321814 | 0.051744 | 0.270071 | 21 | 21 | 21 | 0 | 0 | 13 | 0.20435 | 0.00000 | 0.00000 |
| `patterns::tests::the_axis_and_plane_names_round_trip_in_either_case` | 0.000039 | 0.000039 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `patterns::tests::the_demo_cuts_four_then_five_holes_and_six_bolt_holes_and_mirrors_half_an_l` | 2.460517 | 0.020333 | 2.440184 | 12 | 12 | 12 | 0 | 0 | 3 | 2.45482 | 0.00000 | 0.00000 |
| `patterns::tests::the_first_published_pattern_can_name_a_copy_before_another_build_arrives` | 0.018718 | 0.001432 | 0.017287 | 4 | 4 | 4 | 0 | 0 | 4 | 0.01792 | 0.00000 | 0.00000 |
| `patterns::tests::the_linear_gap_uses_the_rounded_up_world_width_of_a_rotated_body` | 0.017903 | 0.001021 | 0.016882 | 2 | 2 | 2 | 0 | 0 | 0 | 0.01722 | 0.00000 | 0.00000 |
| `patterns::tests::the_status_counts_copies_of_the_row_not_holes` | 2.911361 | 0.152599 | 2.758762 | 68 | 68 | 68 | 0 | 0 | 57 | 2.65035 | 0.00000 | 0.00000 |
| `patterns::tests::the_toolbar_and_property_widgets_dispatch_all_three_commands_and_their_new_controls` | 0.086970 | 0.074544 | 0.012427 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `patterns::tests::the_written_turn_keeps_the_half_thousandth_of_a_degree` | 0.058613 | 0.001335 | 0.057279 | 2 | 2 | 2 | 0 | 0 | 1 | 0.05811 | 0.00000 | 0.00000 |
| `picks::tests::a_plain_click_on_an_objects_row_drops_its_picked_parts_and_a_shift_click_keeps_them` | 0.066315 | 0.062363 | 0.003952 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00402 | 0.00000 | 0.00000 |
| `picks::tests::move_and_rotate_feedback_use_a_single_space_before_the_value` | 0.062974 | 0.062974 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `picks::tests::selecting_another_row_reports_the_removal_of_an_unfinished_empty_sketch` | 0.061326 | 0.061135 | 0.000191 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `picks::tests::undo_and_redo_name_creation_edit_and_deletion` | 0.061854 | 0.061854 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `picks::tests::undo_and_redo_restore_the_ordered_selection_on_each_side_of_an_edit` | 0.064485 | 0.064485 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `picks::tests::undoing_a_parameter_edit_keeps_the_parent_selected_for_inspection` | 0.064026 | 0.062930 | 0.001096 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `picks::tests::undoing_deletion_from_a_part_heading_restores_the_heading_even_when_it_shares_a_feature_id` | 0.064265 | 0.064265 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `planes::plane_says_why_it_refuses_a_round_face` | 0.101048 | 0.063268 | 0.037780 | 1 | 1 | 1 | 0 | 0 | 1 | 0.03810 | 0.00000 | 0.00000 |
| `planes::tests::accepting_the_same_plane_pick_keeps_the_evaluated_frame` | 0.063684 | 0.063684 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `planes::tests::plane_with_nothing_picked_waits_and_takes_a_base_plane_a_face_or_leaves` | 0.068835 | 0.066347 | 0.002488 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00248 | 0.00000 | 0.00000 |
| `planes::tests::repairing_a_midway_plane_requests_both_earlier_supports` | 0.015570 | 0.001240 | 0.014331 | 6 | 6 | 6 | 0 | 0 | 4 | 0.01495 | 0.00000 | 0.00000 |
| `planes::tests::the_plane_button_starts_on_top_and_the_distance_field_accepts_length_units` | 0.066146 | 0.066146 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `recent::tests::an_inherited_descriptor_cannot_block_the_next_recent_writer` | 0.000675 | 0.000675 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `recent::tests::an_unrecognised_list_is_reported_and_its_bytes_survive` | 0.000874 | 0.000874 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `recent::tests::an_update_waits_while_another_writer_holds_the_list_and_is_applied` | 0.001759 | 0.000730 | 0.001029 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `recent::tests::last_ten_moves_an_existing_path_to_the_front_and_a_missing_row_is_removable` | 0.018303 | 0.018303 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `recent::tests::looking_at_recent_needs_no_writer_lock_and_does_not_create_files` | 0.001618 | 0.001618 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `recent::tests::matching_basenames_in_different_folders_remain_distinguishable` | 0.000022 | 0.000022 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `recent::tests::simultaneous_updates_keep_both_paths_and_escaped_filenames_round_trip` | 0.003345 | 0.000688 | 0.002657 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `recovery::tests::a_claim_waits_for_another_windows_scan_but_not_for_an_owner` | 0.033013 | 0.002721 | 0.030292 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `recovery::tests::a_failed_replacement_leaves_the_previous_ordinary_document_readable` | 0.002500 | 0.002500 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `recovery::tests::a_live_record_cannot_be_claimed_or_discarded_even_from_an_earlier_offer` | 0.002472 | 0.002472 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `recovery::tests::a_redirected_private_copy_or_clean_marker_cannot_write_the_original_document` | 0.003155 | 0.003155 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `recovery::tests::an_inherited_descriptor_cannot_hide_a_released_recovery_record` | 0.002021 | 0.002021 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `recovery::tests::an_old_offer_cannot_discard_a_replacement_with_identical_length_and_timestamp` | 0.002442 | 0.002442 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `recovery::tests::opening_a_path_finds_only_its_newer_copies_and_observes_a_symlink_alias` | 0.003433 | 0.003433 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `recovery::tests::original_identity_and_bytes_survive_recovery_including_an_empty_recovered_document` | 0.003796 | 0.003796 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `recovery::tests::the_recovery_offer_gives_its_time_as_the_persons_clock_shows_it` | 0.002800 | 0.002800 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `recovery::tests::unreadable_metadata_does_not_hide_a_second_good_document_or_delete_either` | 0.003797 | 0.003797 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `refresh::tests::a_failure_in_the_first_feature_with_a_mirror_after_it` | 66.918974 | 26.821450 | 40.097524 | 25 | 0 | 16 | 4 | 0 | 8 | 38.87388 | 0.06948 | 25.49933 |
| `refresh::tests::a_failure_in_the_last_feature_and_two_in_one_round_are_named_as_they_are` | 7.755585 | 4.236482 | 3.519103 | 325 | 0 | 315 | 174 | 0 | 284 | 3.44918 | 0.04508 | 4.02290 |
| `refresh::tests::a_first_solid_that_cannot_build_is_the_one_failure_and_what_stands_on_it_waits` | 4.970015 | 2.519137 | 2.450878 | 153 | 0 | 125 | 125 | 0 | 125 | 2.41394 | 2.41384 | 2.24901 |
| `refresh::tests::a_fit_pressed_before_the_first_part_is_shown_fits_the_part_when_it_arrives` | 0.131290 | 0.128728 | 0.002562 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00268 | 0.00000 | 0.00000 |
| `refresh::tests::a_repair_by_undo_before_the_last_answer_and_a_second_part_that_is_fine` | 6.519597 | 2.653817 | 3.865780 | 214 | 13 | 200 | 141 | 0 | 198 | 3.82035 | 2.80792 | 2.43272 |
| `refresh::tests::an_approximate_feature_in_the_middle_of_a_failing_round_never_reads_failed` | 2.114851 | 1.452481 | 0.662370 | 11 | 0 | 1 | 0 | 0 | 0 | 0.44159 | 0.00000 | 1.29103 |
| `refresh::tests::an_undo_while_the_round_runs_leaves_nothing_failed` | 8.075719 | 3.476115 | 4.599604 | 185 | 0 | 185 | 141 | 0 | 177 | 4.53567 | 2.69076 | 3.23347 |
| `refresh::tests::drafts::a_radial_holes_angle_field_and_its_sentence_say_one_number` | 0.531309 | 0.328389 | 0.202920 | 5 | 5 | 5 | 0 | 0 | 5 | 0.19909 | 0.00000 | 0.00000 |
| `refresh::tests::drafts::a_radial_holes_from_end_and_angle_survive_coordinate_refreshes` | 0.108994 | 0.067290 | 0.041704 | 1 | 1 | 1 | 0 | 0 | 1 | 0.04085 | 0.00000 | 0.00000 |
| `refresh::tests::drafts::a_save_confirmation_refreshes_the_panel_without_taking_the_next_draft` | 0.093834 | 0.091326 | 0.002508 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.02378 |
| `refresh::tests::drafts::a_sketch_dimension_being_typed_survives_its_parts_failed_history` | 6.336312 | 2.102562 | 4.233750 | 154 | 0 | 147 | 108 | 0 | 146 | 4.18797 | 3.08211 | 1.68651 |
| `refresh::tests::drafts::changing_the_section_plane_preserves_an_uncommitted_offset` | 0.067774 | 0.067733 | 0.000041 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `refresh::tests::drafts::committed_chamfer_drops_stale_history_and_escape_restores_the_newest_size` | 6.662088 | 2.426310 | 4.235777 | 215 | 0 | 208 | 208 | 7 | 208 | 4.17932 | 4.14352 | 1.94686 |
| `refresh::tests::drafts::failed_history_preserves_the_chamfer_draft_through_return_and_save` | 11.573890 | 4.595164 | 6.978726 | 447 | 0 | 433 | 430 | 14 | 433 | 6.86804 | 6.58606 | 3.60656 |
| `refresh::tests::drafts::opening_a_file_commits_the_old_names_draft_before_confirming_the_switch` | 0.077521 | 0.077024 | 0.000498 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00216 |
| `refresh::tests::drafts::pattern_count_and_placement_keep_their_drafts_across_refresh` | 0.074318 | 0.074318 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `refresh::tests::drafts::tab_to_name_then_click_another_row_commits_both_fields_to_the_chamfer` | 5.117166 | 1.843587 | 3.273580 | 216 | 0 | 209 | 209 | 7 | 209 | 3.22029 | 3.18947 | 1.46325 |
| `refresh::tests::drafts::undo_while_typing_preserves_the_draft_and_escape_uses_the_undone_value` | 3.405614 | 1.303112 | 2.102502 | 63 | 0 | 63 | 63 | 0 | 63 | 2.08103 | 2.08103 | 1.15493 |
| `refresh::tests::health_table::a_full_count_is_the_tree_s_and_its_own_receipt_s_in_every_order` | 894.686201 | 366.958879 | 527.727322 | 15895 | 66 | 15895 | 15450 | 0 | 15858 | 452.30573 | 432.75734 | 348.66160 |
| `refresh::tests::health_table::a_notice_is_said_in_the_take_the_tree_shows_it_while_a_long_build_is_pending_chamfer` | 95.915344 | 37.018121 | 58.897223 | 2217 | 0 | 2196 | 2109 | 0 | 2176 | 58.04895 | 55.12324 | 34.98196 |
| `refresh::tests::health_table::a_notice_is_said_in_the_take_the_tree_shows_it_while_a_long_build_is_pending_mirrors` | 949.770763 | 367.170032 | 582.600731 | 19653 | 0 | 19648 | 19446 | 0 | 19624 | 467.44797 | 463.09871 | 357.18068 |
| `refresh::tests::health_table::a_notice_is_said_in_the_take_the_tree_shows_it_while_a_long_build_is_pending_point` | 31.446659 | 20.060083 | 11.386577 | 252 | 12 | 252 | 226 | 0 | 245 | 10.65437 | 9.89701 | 18.66740 |
| `refresh::tests::health_table::an_unheld_end_is_health_on_a_chamfer_in_every_order` | 34.655249 | 21.269530 | 13.385719 | 242 | 33 | 242 | 195 | 0 | 233 | 13.15644 | 9.22208 | 18.09576 |
| `refresh::tests::health_table::an_unheld_end_is_health_on_a_fillet_in_every_order` | 23.609828 | 18.928474 | 4.681355 | 308 | 0 | 308 | 298 | 0 | 301 | 4.54173 | 4.41476 | 15.19481 |
| `refresh::tests::health_table::an_unheld_end_is_health_on_a_sketch_in_every_order` | 934.637851 | 327.610864 | 607.026988 | 5313 | 0 | 5313 | 5083 | 0 | 5273 | 603.53295 | 575.46700 | 314.21168 |
| `refresh::tests::health_table::finding_a_an_edit_at_once_after_opening` | 434.234027 | 132.820789 | 301.413238 | 5424 | 0 | 5424 | 5221 | 0 | 5424 | 260.21072 | 240.97889 | 131.81434 |
| `refresh::tests::health_table::finding_b_a_failing_size_before_the_last_edit_s_counts` | 987.384363 | 489.527537 | 497.856825 | 15720 | 0 | 15401 | 15292 | 284 | 15380 | 443.63148 | 434.49878 | 472.73714 |
| `refresh::tests::health_table::finding_b_a_rename_before_the_last_edit_s_counts` | 1,091.364607 | 600.594524 | 490.770083 | 14628 | 0 | 14628 | 14628 | 0 | 14628 | 406.34211 | 406.34211 | 580.77705 |
| `refresh::tests::health_table::finding_b_a_suppress_before_the_last_edit_s_counts` | 1,218.346888 | 643.536104 | 574.810785 | 14112 | 0 | 14112 | 13930 | 0 | 14099 | 508.54728 | 497.67942 | 623.53638 |
| `refresh::tests::health_table::finding_c_a_cancel_after_the_counts` | 1,112.731076 | 620.247657 | 492.483420 | 14628 | 0 | 14628 | 14628 | 0 | 14628 | 407.89860 | 407.89860 | 599.69267 |
| `refresh::tests::health_table::finding_c_a_selection_after_the_counts` | 1,069.241778 | 575.674658 | 493.567120 | 14628 | 0 | 14628 | 14628 | 0 | 14628 | 408.62011 | 408.62011 | 556.80995 |
| `refresh::tests::health_table::finding_d_a_sketch_s_cue` | 1,160.790834 | 635.744336 | 525.046498 | 15240 | 0 | 15240 | 15026 | 0 | 15240 | 433.99376 | 430.17252 | 617.08998 |
| `refresh::tests::health_table::finding_d_delete_s_question` | 1,088.567423 | 589.500925 | 499.066498 | 14628 | 0 | 14628 | 14628 | 0 | 14628 | 412.82949 | 412.82949 | 570.93391 |
| `refresh::tests::health_table::finding_d_new_s_question` | 1,156.240931 | 634.175224 | 522.065707 | 18480 | 0 | 18480 | 18134 | 0 | 18480 | 432.64309 | 429.09991 | 613.73043 |
| `refresh::tests::health_table::finding_d_new_while_a_short_count_arrives` | 16.729430 | 11.602541 | 5.126889 | 154 | 11 | 154 | 143 | 0 | 154 | 4.85452 | 4.82446 | 10.26632 |
| `refresh::tests::health_table::health_a_failing_part_beside_a_part_that_only_waits` | 513.634548 | 272.226763 | 241.407785 | 10480 | 78 | 8528 | 8411 | 6 | 8523 | 237.49763 | 233.68844 | 254.13441 |
| `refresh::tests::health_table::health_a_failing_row_and_a_suppressed_row` | 170.505217 | 137.909762 | 32.595455 | 3574 | 0 | 2658 | 2592 | 830 | 2630 | 31.63785 | 24.68967 | 123.59157 |
| `refresh::tests::health_table::health_a_failing_row_in_the_middle` | 672.872651 | 348.287530 | 324.585122 | 21248 | 24 | 20281 | 19810 | 888 | 20272 | 319.18711 | 307.77795 | 329.72488 |
| `refresh::tests::health_table::health_five_failing_parts` | 2,034.684791 | 1,085.710858 | 948.973933 | 2095 | 0 | 1247 | 1213 | 822 | 1232 | 941.60075 | 914.83910 | 1,015.88789 |
| `refresh::tests::health_table::health_one_part_nothing_failing` | 411.801407 | 177.981599 | 233.819808 | 8533 | 78 | 8473 | 8089 | 58 | 8463 | 230.82245 | 219.73297 | 165.04431 |
| `refresh::tests::health_table::health_rolled_back_above_the_failure` | 601.464977 | 307.458419 | 294.006557 | 14894 | 24 | 14294 | 14199 | 591 | 14294 | 290.18517 | 284.34736 | 291.02793 |
| `refresh::tests::health_table::health_rolled_back_below_the_failure` | 562.656811 | 303.005797 | 259.651014 | 14479 | 24 | 13827 | 13522 | 600 | 13827 | 256.05044 | 247.30378 | 285.92655 |
| `refresh::tests::health_table::health_the_first_row_failing` | 366.378427 | 166.686298 | 199.692129 | 5737 | 6 | 4172 | 4168 | 6 | 4172 | 197.76819 | 194.75076 | 154.39731 |
| `refresh::tests::health_table::health_the_last_row_failing` | 480.059502 | 276.016671 | 204.042831 | 627 | 0 | 381 | 362 | 236 | 376 | 197.98885 | 189.91408 | 246.00491 |
| `refresh::tests::health_table::health_three_failing_parts` | 1,335.521882 | 737.572993 | 597.948889 | 1337 | 0 | 804 | 776 | 515 | 803 | 591.69739 | 574.41883 | 673.42805 |
| `refresh::tests::health_table::health_two_parts_failing_alike` | 1,547.560637 | 778.000879 | 769.559758 | 26938 | 1794 | 26506 | 23816 | 386 | 26490 | 756.87701 | 619.44984 | 734.08813 |
| `refresh::tests::health_table::health_twofail_as_saved` | 86.747818 | 70.873606 | 15.874211 | 2038 | 0 | 1436 | 1397 | 526 | 1433 | 15.32325 | 8.28766 | 61.44386 |
| `refresh::tests::health_table::health_twofail_built` | 115.439752 | 86.393416 | 29.046335 | 2102 | 0 | 1611 | 1595 | 431 | 1611 | 28.31925 | 23.56437 | 75.20941 |
| `refresh::tests::health_table::new_s_question_keeps_the_bar_while_a_failure_arrives_in_every_order` | 186.633198 | 90.612707 | 96.020491 | 4746 | 0 | 4535 | 4535 | 210 | 4535 | 94.82274 | 93.62782 | 86.46784 |
| `refresh::tests::health_table::nothing_of_a_part_is_shown_when_no_row_of_it_built` | 0.449615 | 0.352478 | 0.097137 | 4 | 0 | 2 | 0 | 0 | 2 | 0.09644 | 0.00000 | 0.26431 |
| `refresh::tests::health_table::notices::a_repeat_that_adds_nothing_is_said_in_every_order` | 4.029497 | 3.316244 | 0.713253 | 22 | 0 | 22 | 20 | 0 | 20 | 0.66917 | 0.61759 | 2.68334 |
| `refresh::tests::health_table::notices::an_unheld_end_among_the_three_said_leaves_a_union_counted_in_every_order` | 9.625838 | 7.757626 | 1.868212 | 99 | 0 | 99 | 94 | 0 | 96 | 1.81813 | 1.70531 | 6.91005 |
| `refresh::tests::health_table::notices::an_unheld_end_that_is_the_fourth_notice_is_counted_and_not_said_in_every_order` | 123.255404 | 54.290875 | 68.964529 | 1375 | 0 | 1375 | 1330 | 0 | 1358 | 68.37699 | 65.56048 | 52.06883 |
| `refresh::tests::health_table::notices::combine_warnings_past_three_are_counted_in_every_order` | 8.464851 | 7.058563 | 1.406288 | 99 | 0 | 99 | 90 | 0 | 94 | 1.36871 | 1.23127 | 5.98562 |
| `refresh::tests::health_table::notices::selecting_a_short_row_says_its_count_once_without_its_name` | 1.371279 | 0.992428 | 0.378851 | 14 | 1 | 14 | 13 | 0 | 14 | 0.35693 | 0.35477 | 0.82885 |
| `refresh::tests::health_table::the_cost_of_one_edit_of_a_thirty_row_part` | 357.255858 | 127.091481 | 230.164378 | 116 | 0 | 101 | 0 | 0 | 0 | 225.84945 | 0.00000 | 60.47289 |
| `refresh::tests::health_table::the_reviewers_findings_in_every_order` | 343.677822 | 174.457678 | 169.220144 | 6057 | 286 | 5750 | 5462 | 283 | 5750 | 166.78619 | 146.90042 | 163.58014 |
| `refresh::tests::health_table::twofail_steps_status_by_status` | 2.453873 | 2.155263 | 0.298611 | 45 | 0 | 34 | 31 | 10 | 34 | 0.29001 | 0.12202 | 1.92006 |
| `refresh::tests::meanings::a_typed_value_belongs_to_the_axis_dimension_as_it_was` | 46.442357 | 26.083228 | 20.359130 | 2574 | 0 | 2559 | 2198 | 7 | 2556 | 19.59041 | 17.92937 | 24.33502 |
| `refresh::tests::meanings::a_typed_value_belongs_to_the_chamfer_as_it_was` | 24.079155 | 12.687240 | 11.391915 | 785 | 0 | 778 | 740 | 7 | 778 | 11.12777 | 9.22458 | 11.73829 |
| `refresh::tests::meanings::a_typed_value_belongs_to_the_cylinder_hole_as_it_was` | 77.319592 | 50.182499 | 27.137093 | 5704 | 28 | 5679 | 4269 | 7 | 5655 | 24.98529 | 11.27334 | 46.06810 |
| `refresh::tests::meanings::a_typed_value_belongs_to_the_extrude_as_it_was` | 25.661767 | 12.344293 | 13.317474 | 1871 | 0 | 1834 | 1734 | 13 | 1801 | 12.07760 | 10.86506 | 11.59181 |
| `refresh::tests::meanings::a_typed_value_belongs_to_the_extrude_cut_as_it_was` | 30.052047 | 15.593148 | 14.458899 | 1529 | 0 | 1513 | 1207 | 2 | 1489 | 14.01095 | 8.52494 | 14.68408 |
| `refresh::tests::meanings::a_typed_value_belongs_to_the_fillet_as_it_was` | 15.691454 | 8.327554 | 7.363900 | 881 | 0 | 867 | 791 | 10 | 867 | 7.10751 | 7.00968 | 7.59500 |
| `refresh::tests::meanings::a_typed_value_belongs_to_the_mirror_as_it_was` | 46.954729 | 25.095318 | 21.859411 | 1684 | 0 | 1666 | 1305 | 11 | 1559 | 21.36493 | 8.59119 | 23.65013 |
| `refresh::tests::meanings::a_typed_value_belongs_to_the_pattern_as_it_was` | 41.630230 | 28.479523 | 13.150707 | 2451 | 26 | 2432 | 1754 | 4 | 2422 | 12.30106 | 8.28757 | 26.38902 |
| `refresh::tests::meanings::a_typed_value_belongs_to_the_pattern_in_two_directions_as_it_was` | 56.597908 | 41.388894 | 15.209014 | 3839 | 26 | 3817 | 2868 | 7 | 3804 | 13.84206 | 8.86249 | 38.28730 |
| `refresh::tests::meanings::a_typed_value_belongs_to_the_revolve_as_it_was` | 43.416941 | 26.458323 | 16.958618 | 1789 | 0 | 1778 | 1394 | 0 | 1776 | 16.30897 | 14.55360 | 24.90237 |
| `refresh::tests::meanings::a_typed_value_belongs_to_the_sketch_hole_as_it_was` | 222.406881 | 106.654750 | 115.752131 | 4966 | 0 | 4921 | 4230 | 29 | 4832 | 113.89573 | 71.99563 | 101.35824 |
| `refresh::tests::meanings::a_typed_value_is_kept_through_what_does_not_change_its_meaning` | 35.502225 | 17.179690 | 18.322535 | 508 | 13 | 508 | 274 | 0 | 487 | 18.11754 | 10.21805 | 16.08749 |
| `refresh::tests::meanings::every_check_box_of_the_properties_panel_is_a_control_of_its_rows` | 0.000037 | 0.000037 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `refresh::tests::meanings::every_panel_of_the_table_is_run` | 0.000036 | 0.000036 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `refresh::tests::orders::a_box_whose_fillet_and_hole_fail_shows_the_box_in_every_order` | 20.384814 | 16.267987 | 4.116827 | 400 | 0 | 299 | 294 | 91 | 294 | 4.02924 | 3.62576 | 14.67929 |
| `refresh::tests::orders::a_failing_part_that_is_not_shown_is_named_in_every_order` | 229.926649 | 106.368193 | 123.558456 | 3489 | 182 | 3358 | 3088 | 117 | 3358 | 121.45280 | 102.89322 | 101.03090 |
| `refresh::tests::orders::a_first_solid_beside_another_failing_part_in_every_order` | 397.452005 | 178.696209 | 218.755796 | 6835 | 182 | 6160 | 5805 | 26 | 6141 | 215.36683 | 196.58632 | 169.28493 |
| `refresh::tests::orders::a_first_solid_that_cannot_build_in_every_order` | 62.182442 | 28.200944 | 33.981497 | 994 | 0 | 693 | 693 | 0 | 693 | 33.67777 | 33.67631 | 25.60450 |
| `refresh::tests::orders::a_name_with_a_full_stop_is_said_whole_in_every_order` | 250.376915 | 120.550959 | 129.825956 | 4375 | 182 | 4242 | 3972 | 118 | 4241 | 127.48592 | 111.94532 | 114.54882 |
| `refresh::tests::orders::a_part_with_two_causes_in_every_order` | 91.333736 | 43.689708 | 47.644028 | 1947 | 0 | 1859 | 1859 | 88 | 1859 | 47.11340 | 46.60452 | 41.52919 |
| `refresh::tests::orders::a_receipt_that_holds_the_parts_words_stands_in_every_order` | 65.079237 | 29.241921 | 35.837316 | 840 | 0 | 693 | 693 | 0 | 693 | 35.53706 | 35.53634 | 27.23298 |
| `refresh::tests::orders::a_rolled_back_union_whose_tool_fails_shows_its_stock_in_every_order` | 489.855615 | 190.230423 | 299.625192 | 677 | 0 | 628 | 578 | 0 | 607 | 295.20843 | 267.10840 | 180.09875 |
| `refresh::tests::orders::rolled_back_above_a_feature_that_fails_names_it_in_every_order` | 80.379496 | 38.595508 | 41.783988 | 1342 | 0 | 1298 | 1298 | 44 | 1298 | 41.35939 | 41.10455 | 36.49047 |
| `refresh::tests::orders::the_part_not_rolled_back_names_its_failure_once_in_every_order` | 91.909272 | 42.514085 | 49.395186 | 1837 | 0 | 1760 | 1760 | 77 | 1760 | 48.87198 | 48.44319 | 40.51497 |
| `refresh::tests::orders::the_redrawn_link_shows_the_row_that_built_in_every_order` | 135.686670 | 53.830089 | 81.856581 | 1826 | 0 | 1826 | 1749 | 0 | 1798 | 80.96317 | 74.37233 | 53.06194 |
| `refresh::tests::orders::the_status_counts_the_waiting_rows_in_every_order` | 163.131051 | 75.201605 | 87.929446 | 4077 | 14 | 3598 | 3537 | 0 | 3597 | 86.62613 | 86.45129 | 69.88107 |
| `refresh::tests::orders::three_parts_that_fail_in_one_edit_are_all_named_in_every_order` | 343.650192 | 155.347279 | 188.302913 | 4371 | 416 | 4180 | 3760 | 177 | 4180 | 186.03096 | 154.41137 | 147.70083 |
| `refresh::tests::orders::two_failures_one_above_and_one_below_the_bar_in_every_order` | 75.204697 | 35.685255 | 39.519441 | 1342 | 0 | 1298 | 1298 | 44 | 1298 | 39.12331 | 38.86592 | 33.53295 |
| `refresh::tests::orders::two_parts_that_fail_alike_are_both_said_in_every_order` | 251.863497 | 110.563001 | 141.300496 | 3710 | 364 | 3650 | 3286 | 59 | 3650 | 139.18633 | 110.10907 | 104.44746 |
| `refresh::tests::orders::two_parts_that_fail_in_one_edit_are_both_named_in_every_order` | 385.728593 | 177.579199 | 208.149394 | 10929 | 182 | 10430 | 10156 | 442 | 10416 | 204.40287 | 180.57539 | 169.86777 |
| `refresh::tests::rolled_back_the_chamfer_alone_reads_failed` | 6.597705 | 3.332720 | 3.264985 | 122 | 0 | 118 | 118 | 4 | 118 | 3.23323 | 3.21396 | 3.11363 |
| `refresh::tests::seed_off::a_repeat_with_nothing_to_repeat_reads_its_bare_name_and_claims_no_cut` | 105.294033 | 46.675204 | 58.618830 | 1900 | 0 | 1900 | 1373 | 0 | 1861 | 51.00005 | 22.38726 | 44.03438 |
| `refresh::tests::the_designers_bracket_chamfer_too_large_names_only_the_chamfer` | 7.617749 | 3.632522 | 3.985227 | 167 | 0 | 160 | 160 | 7 | 160 | 3.94180 | 3.90518 | 3.45627 |
| `refresh::tests::the_measure_line_is_exact` | 0.081979 | 0.000980 | 0.080998 | 2 | 2 | 2 | 0 | 0 | 1 | 0.08151 | 0.00000 | 0.00000 |
| `refresh::tests::the_status_counts_the_waiting_rows_the_tree_shows_in_every_part` | 31.374126 | 14.159062 | 17.215063 | 874 | 3 | 771 | 768 | 0 | 771 | 16.94431 | 16.92618 | 13.01260 |
| `refresh::tests::the_title_names_the_file_and_marks_unsaved_changes` | 0.000023 | 0.000023 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `replacement::an_already_validated_body_keeps_its_mesh_when_a_duplicate_preview_arrives` | 0.078110 | 0.077948 | 0.000162 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `replacement::disconnected_hole_fields_finish_with_visible_failure` | 0.075961 | 0.075961 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `replacement::losing_the_geometry_worker_reports_failure_in_the_window_and_releases_pending_jobs` | 0.076178 | 0.076016 | 0.000162 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `replacement::tests::a_replacement_uses_the_picks_and_section_that_are_current_at_publication` | 0.081683 | 0.078624 | 0.003059 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00301 | 0.00000 | 0.00000 |
| `replacement::tests::an_exact_result_supersedes_queued_previews_and_duplicate_exact_replies` | 0.086172 | 0.083213 | 0.002959 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00290 | 0.00000 | 0.00000 |
| `replacement::tests::editing_another_body_does_not_lose_a_pending_named_exact_result` | 0.082749 | 0.079861 | 0.002888 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00287 | 0.00000 | 0.00000 |
| `replacement::tests::replacement_follows_the_named_short_edge_and_reports_a_different_owner_at_the_same_point` | 0.087547 | 0.079024 | 0.008523 | 3 | 3 | 3 | 0 | 0 | 1 | 0.00881 | 0.00000 | 0.00000 |
| `replies::tests::a_feature_reply_waits_for_the_focused_property_to_be_committed` | 0.076760 | 0.076760 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `replies::tests::a_notice_follows_the_receipt_of_save_undo_and_redo` | 0.676407 | 0.255124 | 0.421283 | 12 | 12 | 12 | 0 | 0 | 10 | 0.31258 | 0.00000 | 0.00931 |
| `replies::tests::mirror_reply_preserves_the_source_name_being_typed` | 0.084856 | 0.084205 | 0.000651 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `replies::tests::returning_from_revolve_applies_the_angle_field_and_discards_stale_replies` | 0.158202 | 0.082774 | 0.075428 | 1 | 1 | 1 | 0 | 0 | 0 | 0.07367 | 0.00000 | 0.00000 |
| `replies::tests::the_receipt_invariant_runs_while_a_save_is_in_progress` | 0.227341 | 0.083902 | 0.143439 | 4 | 4 | 4 | 0 | 0 | 4 | 0.10967 | 0.00000 | 0.00022 |
| `revolve_axis::tests::a_line_picked_last_in_the_sketch_is_the_axis_and_a_stale_choice_is_refused` | 0.134315 | 0.002768 | 0.131547 | 2 | 2 | 2 | 0 | 0 | 0 | 0.12891 | 0.00000 | 0.00000 |
| `revolve_axis::tests::an_older_files_revolve_opens_as_it_was_and_its_axis_field_names_both_axes_alike` | 0.000254 | 0.000254 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `revolve_axis::tests::revolve_first_waits_for_one_closed_sketch_then_asks_the_same_axis_question` | 0.079919 | 0.079919 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `revolve_axis::tests::several_centrelines_are_offered_by_name_and_one_is_taken_without_asking` | 0.202294 | 0.004558 | 0.197736 | 3 | 3 | 3 | 0 | 0 | 2 | 0.19586 | 0.00000 | 0.00000 |
| `revolve_axis::tests::the_horizontal_axis_is_added_to_the_sketch_with_the_revolve_in_one_undo_step` | 0.114304 | 0.002088 | 0.112216 | 2 | 2 | 2 | 0 | 0 | 1 | 0.11187 | 0.00000 | 0.00000 |
| `revolve_axis::tests::with_no_centreline_revolve_asks_and_offers_the_axis_the_profile_does_not_cross_first` | 0.060780 | 0.002030 | 0.058750 | 2 | 2 | 2 | 0 | 0 | 2 | 0.05867 | 0.00000 | 0.00000 |
| `rotate::escaping_a_move_or_rotation_restores_every_selected_pose_and_preserves_undo_and_redo` | 0.133103 | 0.084792 | 0.048312 | 2 | 2 | 2 | 0 | 0 | 2 | 0.04860 | 0.00000 | 0.00000 |
| `sections::draft_tests::a_draft_edit_uses_degrees_preserves_height_and_both_sides_and_undo_restores_the_exact_measure` | 0.001487 | 0.001487 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sections::draft_tests::a_draft_that_collapses_keeps_the_last_good_mesh_marks_failure_and_rebuilds_on_undo` | 0.086746 | 0.003149 | 0.083597 | 5 | 5 | 3 | 0 | 0 | 1 | 0.08564 | 0.00000 | 0.00000 |
| `sections::draft_tests::draft_follows_depth_precedes_both_sides_and_defaults_to_zero_in_the_properties` | 0.080341 | 0.080341 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sections::draft_tests::the_properties_panel_shows_the_exact_volume_of_the_drafted_boss` | 0.442653 | 0.002086 | 0.440567 | 1 | 1 | 1 | 0 | 0 | 0 | 0.44210 | 0.00000 | 0.00000 |
| `sections::tests::a_loft_refuses_coincident_tilted_empty_multiple_nested_and_repeated_sections_without_an_edit` | 0.000391 | 0.000391 | 0.000000 | 4 | 4 | 0 | 0 | 0 | 0 | 0.00001 | 0.00000 | 0.00000 |
| `sections::tests::a_new_command_an_edit_or_a_selection_change_discards_a_pending_sweep` | 0.143481 | 0.002556 | 0.140925 | 3 | 3 | 3 | 0 | 0 | 2 | 0.14241 | 0.00000 | 0.00000 |
| `sections::tests::a_section_reply_commits_the_focused_name_to_its_rendered_sketch_before_selecting_the_body` | 0.173393 | 0.165886 | 0.007506 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00483 | 0.00000 | 0.00000 |
| `sections::tests::finishing_a_sketch_counts_both_its_outlines_and_its_paths` | 0.000129 | 0.000129 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sections::tests::finishing_a_sketch_says_a_centreline_as_a_centreline` | 0.000194 | 0.000194 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sections::tests::loft_orders_three_sections_by_signed_distance_along_the_first_selected_normal_in_one_undo` | 0.008524 | 0.008524 | 0.000000 | 2 | 2 | 0 | 0 | 0 | 0 | 0.00001 | 0.00000 | 0.00000 |
| `sections::tests::missing_multiple_branched_crossing_and_sharp_paths_leave_the_sweep_inputs_untouched` | 0.000392 | 0.000392 | 0.000000 | 2 | 2 | 0 | 0 | 0 | 0 | 0.00001 | 0.00000 | 0.00000 |
| `sections::tests::section_commands_refuse_planes_in_either_slot_without_changing_selection` | 0.000105 | 0.000105 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sections::tests::section_properties_name_the_live_inputs_show_the_mesh_measure_and_draw_the_owned_sketches` | 0.168161 | 0.165409 | 0.002753 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sections::tests::sweep_and_loft_buttons_keep_an_empty_sketch_open_and_report_exhaustion` | 0.081698 | 0.081698 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sections::tests::sweep_prefers_the_first_selected_profile_when_both_orders_build` | 0.002831 | 0.002831 | 0.000000 | 3 | 3 | 0 | 0 | 0 | 0 | 0.00002 | 0.00000 | 0.00000 |
| `sections::tests::sweep_rejects_missing_extra_duplicate_body_and_owned_inputs` | 0.000212 | 0.000212 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sections::tests::sweeping_in_either_selection_order_names_the_profile_selects_the_result_and_takes_one_undo` | 0.096261 | 0.001783 | 0.094478 | 2 | 2 | 2 | 0 | 0 | 2 | 0.09548 | 0.00000 | 0.00000 |
| `sections::tests::the_v010_boss_built_from_its_sketch_has_the_exact_frustum_volume` | 0.437902 | 0.001992 | 0.435910 | 1 | 1 | 1 | 0 | 0 | 0 | 0.43744 | 0.00000 | 0.00000 |
| `sections::tests::the_v010_demo_builds_the_handle_funnel_and_boss_then_a_driving_path_length_changes_the_handle` | 0.078456 | 0.078456 | 0.000000 | 5 | 5 | 0 | 0 | 0 | 0 | 0.00005 | 0.00000 | 0.00000 |
| `sketch_copies::panel_tests::a_curve_ring_refuses_a_free_standing_point_as_its_centre_without_losing_it` | 0.077138 | 0.077138 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_copies::panel_tests::a_row_explains_why_a_curve_centre_or_the_origin_is_not_a_point_seed` | 0.076229 | 0.076229 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_copies::panel_tests::named_direction_uses_the_last_picked_line_and_accepts_signed_spacing` | 0.076483 | 0.076483 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_copies::panel_tests::refreshing_an_edited_sketch_row_keeps_its_focused_count_and_updates_spacing` | 0.078046 | 0.078046 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_copies::panel_tests::ring_can_start_before_picking_and_uses_count_and_a_centre_without_row_fields` | 0.080193 | 0.080193 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_copies::panel_tests::row_and_ring_values_are_refused_in_words_or_made_once` | 1.813255 | 1.813255 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_copies::panel_tests::row_has_named_inputs_and_keeps_them_and_the_picks_after_a_refusal` | 0.076636 | 0.076636 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_copies::panel_tests::row_return_advances_fields_and_selecting_the_seed_or_a_copy_shows_the_saved_values` | 0.079791 | 0.079791 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_copies::panel_tests::selecting_a_legacy_row_copy_explains_why_count_and_spacing_are_unavailable` | 0.077618 | 0.077618 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_copies::panel_tests::selecting_a_point_seed_or_copy_opens_the_row_for_editing` | 0.082597 | 0.082597 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_copies::tests::coordinate_pairs_accept_spaces_including_on_both_sides_of_an_arc` | 0.000074 | 0.000074 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_copies::tests::mirror_uses_either_sketch_axis_with_one_undo_and_no_datum_left_on_refusal` | 0.000498 | 0.000498 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_copies::tests::mirror_uses_the_last_drawing_line_and_refuses_a_round_as_the_last_pick` | 0.000179 | 0.000179 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_copies::tests::row_entries_accept_spaces_commas_expressions_and_units` | 0.000449 | 0.000449 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::arc_tests::an_arc_can_start_a_chain_preview_its_radius_and_then_resume_lines` | 0.000042 | 0.000042 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::arc_tests::backspace_reopens_each_arc_click_and_escape_cancels_the_chain` | 0.000020 | 0.000020 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::arc_tests::clicking_the_first_corner_as_an_arc_end_waits_for_its_through_point` | 0.000026 | 0.000026 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::demo_tests::a_centre_and_any_corner_give_the_same_rectangle_as_typed_sizes` | 0.000174 | 0.000174 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::demo_tests::the_v03_line_chain_and_typed_hole_keep_the_bracket_areas_and_cut_volumes_after_an_edit` | 0.135649 | 0.003438 | 0.132211 | 3 | 3 | 3 | 0 | 0 | 2 | 0.13043 | 0.00000 | 0.00000 |
| `sketch_tools::demo_tests::the_v05_rectangle_and_circle_keep_their_freedom_areas_and_extruded_volumes` | 0.208079 | 0.013976 | 0.194103 | 5 | 5 | 5 | 0 | 0 | 2 | 0.19663 | 0.00000 | 0.00000 |
| `sketch_tools::demo_tests::the_v08_plate_loses_two_corner_scraps_and_a_slot_and_the_half_profile_turns_into_a_ring` | 0.197477 | 0.007347 | 0.190129 | 3 | 3 | 3 | 0 | 0 | 1 | 0.19295 | 0.00000 | 0.00000 |
| `sketch_tools::habit_tests::fix_pressed_first_fixes_each_point_or_curve_clicked_and_stays` | 0.084410 | 0.084410 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::habit_tests::hole_pressed_in_an_open_sketch_finishes_it_and_drills_at_its_points` | 0.086382 | 0.083204 | 0.003177 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00310 | 0.00000 | 0.00000 |
| `sketch_tools::habit_tests::undo_in_a_sketch_just_made_stops_at_the_empty_sketch` | 0.081627 | 0.081390 | 0.000237 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::habit_tests::undo_in_a_sketch_opened_with_edit_sketch_takes_back_its_own_edits_and_stops` | 0.136617 | 0.085665 | 0.050952 | 1 | 1 | 1 | 0 | 0 | 0 | 0.05002 | 0.00000 | 0.00000 |
| `sketch_tools::held_tests::a_chain_between_two_partly_held_ends_gets_each_direction_that_holds_something` | 0.161343 | 0.161343 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::held_tests::a_line_between_two_ends_held_on_the_axis_gets_no_horizontal` | 0.157947 | 0.157947 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::held_tests::a_segment_between_two_partly_held_ends_off_level_keeps_its_joints_and_says_nothing` | 0.153496 | 0.153496 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::held_tests::the_cue_through_the_window_follows_the_next_act` | 0.153551 | 0.153551 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::key_order_tests::escape_cancels_an_arc_at_every_click_boundary_without_committing_a_partial_path` | 0.000025 | 0.000025 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::key_order_tests::pressing_arc_again_or_return_before_the_first_end_keeps_the_requested_arc` | 0.000024 | 0.000024 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::loose_and_slot_tests::a_centreline_needs_two_distinct_ends_and_stays_active_for_another` | 0.000038 | 0.000038 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::loose_and_slot_tests::slot_width_is_twice_the_perpendicular_distance_or_the_full_typed_number` | 0.000031 | 0.000031 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::next_tests::af_row_20_3_typed_says_3_degrees` | 0.000116 | 0.000116 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::next_tests::af_row_20_45_typed_says_45_degrees` | 0.000081 | 0.000081 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::next_tests::af_row_50_typed_pointer_moved_out_of_reach` | 0.000057 | 0.000057 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::next_tests::af_row_50_typed_says_50_and_draws_50` | 0.000047 | 0.000047 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::next_tests::af_row_5_typed_then_deleted` | 0.000099 | 0.000099 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::next_tests::af_row_alt_held_while_hovering_50_typed` | 0.000086 | 0.000086 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::next_tests::af_row_alt_pressed_before_return_turns_the_cue_at_once` | 0.076332 | 0.076253 | 0.000080 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::next_tests::af_row_clicked` | 0.000085 | 0.000085 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::next_tests::af_row_pointer_snapped_onto_the_start` | 0.000035 | 0.000035 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::next_tests::af_row_pointer_snapped_onto_the_start_20_typed` | 0.000092 | 0.000092 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::next_tests::af_row_zoomed_out_300_along_15_up` | 0.000079 | 0.000079 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::next_tests::af_row_zoomed_out_50_along_15_up` | 0.000074 | 0.000074 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::next_tests::the_preview_and_the_status_are_the_segment_the_next_act_makes` | 0.020176 | 0.020176 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::on_curve::tests::an_older_sketch_opens_as_it_was_and_a_coincident_per_corner_ties_it_afterwards` | 0.055156 | 0.001370 | 0.053786 | 1 | 1 | 1 | 0 | 0 | 0 | 0.05438 | 0.00000 | 0.00000 |
| `sketch_tools::on_curve::tests::review::a_chain_corner_at_an_off_grid_crossing_is_tied_to_both_lines` | 0.078642 | 0.078642 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::on_curve::tests::review::a_crossing_beside_a_grid_line_or_on_overlapping_lines_is_saved_where_the_status_named` | 0.153513 | 0.153513 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::on_curve::tests::review::a_drag_that_cannot_reach_the_curve_is_not_tied_to_it` | 0.077824 | 0.077824 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::on_curve::tests::review::a_point_placed_in_a_large_sketch_is_solved_on_the_sketch_worker` | 0.475085 | 0.382638 | 0.092447 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::on_curve::tests::review::a_point_promised_on_an_arc_is_tied_to_it_and_stays_on_it` | 0.153671 | 0.153671 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::on_curve::tests::review::a_refused_drag_changes_nothing_and_an_accepted_one_says_the_count_after_its_tie` | 0.154141 | 0.154141 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::on_curve::tests::review::beside_the_part_edge_the_click_saves_what_the_hover_named` | 0.159070 | 0.153291 | 0.005779 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00578 | 0.00000 | 0.00000 |
| `sketch_tools::on_curve::tests::review::every_pair_of_targets_saves_what_the_status_named_at_three_zooms` | 15.057181 | 14.476902 | 0.580280 | 192 | 192 | 192 | 0 | 0 | 192 | 0.58632 | 0.00000 | 0.00000 |
| `sketch_tools::on_curve::tests::review::parallel_supports_far_from_the_origin_are_not_pulled_together` | 0.148731 | 0.148731 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::on_curve::tests::review::undo_at_the_history_limit_says_so` | 0.081954 | 0.081954 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::on_curve::tests::the_designers_shaft_stays_solid_when_its_diameter_grows` | 0.225322 | 0.079021 | 0.146301 | 3 | 3 | 3 | 0 | 0 | 1 | 0.14673 | 0.00000 | 0.00000 |
| `sketch_tools::on_curve::tests::the_neighbours_of_a_point_placed_on_a_curve` | 0.076720 | 0.076720 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::on_curve::tests::the_shaft_stays_solid_off_the_origin_at_a_slant_drawn_first_and_on_the_sketchs_axis` | 0.906118 | 0.306827 | 0.599292 | 12 | 12 | 12 | 0 | 0 | 4 | 0.60052 | 0.00000 | 0.00000 |
| `sketch_tools::path_tests::a_level_inference_between_two_fixed_ends_is_left_out_and_the_path_keeps_both_ends` | 0.000302 | 0.000302 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::path_tests::a_middle_corner_is_refused_for_a_line_or_arc_without_changing_the_chain` | 0.000045 | 0.000045 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::path_tests::a_path_needs_one_segment_and_a_rejected_finish_keeps_its_first_corner` | 0.000068 | 0.000068 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::path_tests::a_path_shares_snapped_joints_and_infers_only_adjacent_tangencies_unless_alt_is_held` | 0.000299 | 0.000299 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::path_tests::a_tangency_that_conflicts_between_fixed_ends_keeps_the_path_on_its_four_joints` | 0.002849 | 0.002849 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::path_tests::alt_return_finishes_an_open_path_and_preserves_each_clicks_placement` | 0.077705 | 0.077705 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::path_tests::backspace_retakes_the_arc_and_escape_discards_a_path_at_every_click_boundary` | 0.000122 | 0.000122 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::path_tests::clicking_the_first_corner_closes_a_filled_outline_with_a_line_or_an_arc` | 0.000196 | 0.000196 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::path_tests::escape_in_line_keeps_completed_segments_as_one_undoable_open_path` | 0.000055 | 0.000055 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::path_tests::finish_sketch_keeps_complete_path_segments_and_explains_an_open_outline` | 0.000102 | 0.000102 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::path_tests::line_and_path_report_the_length_from_the_last_corner_to_the_pointer` | 0.000028 | 0.000028 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::path_tests::return_or_a_second_click_on_the_last_corner_finishes_one_open_path_in_one_edit` | 0.000061 | 0.000061 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::path_tests::save_in_a_sketch_keeps_complete_paths_and_guards_an_unfinished_outline` | 0.178523 | 0.173810 | 0.004713 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.01815 |
| `sketch_tools::relations::close_tests::a_close_is_squared_only_by_moving_its_last_corner_alone_and_a_little` | 0.023393 | 0.023393 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::a_free_height_keeps_the_typed_angle_trade` | 0.002806 | 0.002806 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::a_free_neighbour_can_change_a_return_whose_ends_look_fixed` | 0.003473 | 0.003473 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::a_held_last_corner_a_hair_off_on_a_metre_is_said_by_its_distance_on_the_window` | 0.346908 | 0.340803 | 0.006105 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.02615 |
| `sketch_tools::relations::close_tests::a_return_from_the_middle_of_arc_32_keeps_the_tie_and_trades_the_third_length` | 2.035089 | 2.035089 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::a_short_return_keeps_the_trade_when_a_probe_needs_a_finer_solve` | 0.002904 | 0.002904 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::a_trading_close_costs_the_same_number_of_solves_beside_free_curves` | 3.282703 | 3.282703 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::a_typed_angle_near_an_axis_still_holds_the_return_after_the_first_edit` | 1.665096 | 1.665096 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::at_the_close_a_direction_outranks_a_typed_length_in_every_chain_close_direction_and_edit` | 6.939737 | 0.893083 | 6.046654 | 72 | 72 | 72 | 0 | 0 | 48 | 6.15531 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::n177_a_close_hands_the_solver_nothing_it_has_not_been_told_the_size_of` | 0.021894 | 0.021894 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::n181_a_length_gives_way_only_on_a_side_that_runs_back_and_a_hair_only_where_it_takes_it_up` | 0.029200 | 0.029200 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::n181_the_pick` | 0.000029 | 0.000029 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::n182_the_check_includes_points_off_the_chain` | 0.000346 | 0.000346 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::n182_the_cue_moves_only_the_last_corner_and_the_trial_refuses_a_silent_move` | 0.100071 | 0.100071 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::n182_the_trade_must_also_leave_the_corners_where_drawn` | 0.000976 | 0.000976 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::n191_a_click_without_a_relation_summary_still_says_the_close_was_refused` | 0.000019 | 0.000019 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::n191_a_closing_click_cannot_move_the_other_end_of_an_old_line` | 0.080528 | 0.080528 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::n191_exact_contact_also_keeps_the_length_on_a_free_side` | 0.001737 | 0.001737 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::n191_the_reviewers_first_edit_keeps_both_return_lengths` | 0.003342 | 0.003342 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::one_degree_is_said_as_one` | 0.000039 | 0.000039 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::rz9_held_hairs` | 0.027501 | 0.027501 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::rz9_rounding_edge` | 0.123895 | 0.123895 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::square_already_is_square_as_the_words_show_it` | 0.009996 | 0.009996 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::the_closing_click_s_cue_says_where_the_last_corner_goes_and_the_file_has_it_there` | 1.529968 | 1.502585 | 0.027383 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.12686 |
| `sketch_tools::relations::close_tests::the_limit_n172_accepted_is_withdrawn_a_tied_last_corner_on_a_slanted_line_moves_not` | 0.001755 | 0.001755 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::the_path_s_cue_promises_a_close_only_where_its_click_makes_one` | 0.250655 | 0.247381 | 0.003274 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.01759 |
| `sketch_tools::relations::close_tests::the_path_s_refusals_on_its_first_corner_are_said_as_the_line_s` | 0.000063 | 0.000063 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::the_shaft_meant_and_the_l_meant_after_the_designers_first_edit` | 0.279873 | 0.015654 | 0.264219 | 3 | 3 | 3 | 0 | 0 | 2 | 0.26915 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::trade_tests::a_body_sliding_or_turning_at_contact_keeps_the_length` | 1.351915 | 1.351915 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::trade_tests::a_fixed_joint_does_not_charge_another_mechanism_to_the_trade` | 0.006154 | 0.006154 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::trade_tests::over_budget_keeps_the_typed_length_and_says_so` | 0.004088 | 0.004088 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::trade_tests::the_line_tool_keeps_the_staircase_return_length` | 0.084058 | 0.084058 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::trade_tests::two_drags_per_free_point_up_to_the_budget` | 0.016004 | 0.016004 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::close_tests::where_the_trade_does_not_hold_the_receipt_says_what_holds_the_closing_side` | 0.001069 | 0.001069 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::dropping_a_path_end_on_the_origin_adds_a_removable_relation_unless_alt_is_held` | 0.000074 | 0.000074 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::placement_tests::a_document_refusal_keeps_the_arc_draft_and_its_clicks_for_a_retry` | 0.000149 | 0.000149 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::placement_tests::an_outline_infers_the_closing_edge_and_skips_a_free_segment_or_arc_through_click` | 0.000333 | 0.000333 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::placement_tests::return_can_start_a_closing_arc_and_backspace_can_retake_its_end_or_the_first_arc_start` | 0.000022 | 0.000022 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::placement_tests::slot_alt_releases_external_snaps_and_keeps_tangent_parallel_and_equal_radii` | 0.006796 | 0.006796 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::placement_tests::the_circle_and_a_rectangle_drawn_backwards_use_only_the_points_reported_by_the_view` | 0.000173 | 0.000173 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::rectangle_circle_and_slot_centres_stay_on_the_origin_until_the_relation_is_removed` | 0.005586 | 0.005586 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::tests::a_snapped_outline_corner_and_a_forward_tangent_arc_make_removable_relations_in_one_step` | 0.001145 | 0.001145 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::tests::conflicting_inferences_fall_back_to_geometry_and_undo_takes_only_one_step` | 0.000279 | 0.000279 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::tests::exhausting_constraint_ids_refuses_the_drawing_and_keeps_the_draft` | 0.000121 | 0.000121 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::tests::only_lines_within_two_degrees_and_non_free_clicks_get_direction_relations` | 0.000137 | 0.000137 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::tests::outline_id_exhaustion_refuses_an_arc_and_a_slot_but_allows_a_centreline` | 0.000081 | 0.000081 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::trade_component::tests::an_origin_and_a_held_part_edge_are_anchors` | 0.000075 | 0.000075 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::relations::trade_component::tests::each_relation_joins_its_arms_but_their_common_anchor_does_not` | 0.001100 | 0.001100 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::shape_tests::the_path_the_centreline_and_an_arc_read_no_size_and_a_click_is_a_click` | 0.000025 | 0.000025 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::shape_tests::the_status_and_the_preview_are_the_shape_the_next_act_makes` | 0.003682 | 0.003682 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::square_tests::a_pointer_5_px_off_at_100_px_is_a_slope_to_a_click_and_level_to_a_typed_length` | 0.000114 | 0.000114 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::square_tests::a_pointer_6_px_from_the_start_shows_its_angle_with_a_length_typed` | 0.000097 | 0.000097 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::square_tests::a_segment_drawn_square_gets_its_direction_by_one_rule_clicked_or_typed` | 0.006947 | 0.006947 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::square_tests::a_slope_of_2_mm_in_50_is_made_by_two_clicks_as_clicked` | 0.000047 | 0.000047 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::square_tests::a_square_chain_is_never_given_a_direction_it_already_holds` | 0.002673 | 0.002673 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::square_tests::alt_on_a_typed_length_draws_where_the_pointer_shows_with_no_direction` | 0.000068 | 0.000068 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::square_tests::alt_shows_the_angle_and_draws_free_even_in_reach` | 0.000041 | 0.000041 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::square_tests::landing::a_click_on_the_origin_or_an_edge_end_at_the_last_corner_joins_it_and_ends_the_line` | 0.347485 | 0.334749 | 0.012736 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00629 | 0.00000 | 0.02126 |
| `sketch_tools::square_tests::landing::a_click_whose_alt_differs_from_the_cue_s_stores_by_its_own` | 0.173427 | 0.170588 | 0.002839 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.01466 |
| `sketch_tools::square_tests::landing::a_typed_centreline_or_slot_keeps_what_it_has_on_main` | 0.305561 | 0.305561 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::square_tests::landing::another_tool_s_click_on_a_line_level_with_its_first_corner_goes_on_the_line` | 0.080715 | 0.080715 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::square_tests::landing::every_click_stores_what_its_cue_said_and_its_start_stays` | 108.365381 | 105.222478 | 3.142902 | 432 | 432 | 432 | 0 | 0 | 432 | 1.19415 | 0.00000 | 9.58549 |
| `sketch_tools::square_tests::squared_clicks::a_click_held_by_a_point_or_a_line_is_not_squared` | 0.170021 | 0.166754 | 0.003267 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00990 |
| `sketch_tools::square_tests::squared_clicks::a_squared_click_is_saved_where_its_cue_drew_it_and_its_start_stays` | 7.844338 | 7.691524 | 0.152815 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.57731 |
| `sketch_tools::square_tests::squared_clicks::the_designers_squared_clicks_are_saved_where_the_cues_drew_them` | 0.086979 | 0.085355 | 0.001624 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00700 |
| `sketch_tools::square_tests::the_cue_shows_what_the_next_act_makes_within_its_reach` | 0.001602 | 0.001602 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::square_tests::the_designers_profile_is_square_and_its_area_is_1200` | 0.000403 | 0.000403 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::square_tests::the_designers_stepped_profile_typed_square_ends_fully_constrained` | 0.000287 | 0.000287 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::square_tests::the_reviewers_run_one_grid_step_off_ends_fully_constrained_with_area_1200` | 0.000251 | 0.000251 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::square_tests::the_tables_give_the_same_both_ways` | 0.029137 | 0.029137 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::stay_tests::a_on_a_middle_corner_the_cue_says_the_click_s_refusal` | 0.080572 | 0.080572 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::stay_tests::a_point_under_the_last_corner_is_joined_where_the_view_snapped_to_the_corner` | 0.076503 | 0.076503 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::stay_tests::a_size_typed_on_the_first_corner_says_it_closes_the_outline` | 0.076116 | 0.076116 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::stay_tests::a_size_typed_where_the_pointer_rests_on_the_corner_goes_as_before` | 0.149635 | 0.149635 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::stay_tests::alt_a_free_click_that_has_not_left_the_last_click_places_nothing` | 0.077275 | 0.077196 | 0.000079 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::stay_tests::alt_over_a_point_takes_the_tie_away_and_brings_it_back` | 0.076843 | 0.076753 | 0.000089 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::stay_tests::b_on_the_first_corner_of_two_the_cue_says_the_click_s_refusal` | 0.076586 | 0.076586 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::stay_tests::coincident_s_second_click_at_one_place_takes_the_other_point` | 0.151936 | 0.151936 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::stay_tests::e1a_on_the_last_corner_the_typed_size_says_no_tie` | 0.075907 | 0.075907 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::stay_tests::e1b_on_the_only_corner_the_typed_size_says_no_tie` | 0.077892 | 0.077892 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::stay_tests::e2_after_a_typed_click_on_a_point_the_cue_says_what_the_next_click_does` | 0.077293 | 0.077293 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::stay_tests::e3_two_slow_clicks_with_a_size_typed_make_one_segment` | 0.077590 | 0.077590 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::stay_tests::every_cell_makes_what_its_cue_said` | 9.887098 | 9.887098 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::stay_tests::every_cue_that_ends_or_closes_is_what_its_click_does` | 0.738865 | 0.738865 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::stay_tests::on_the_first_corner_the_cue_says_a_click_closes` | 0.075607 | 0.075607 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::stay_tests::return_answers_for_the_size_field_wherever_the_key_focus_is` | 1.449657 | 1.449657 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::stay_tests::where_a_click_makes_nothing_the_cue_says_so_and_draws_nothing` | 0.293203 | 0.293203 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::stay_tests::within_reach_of_the_last_corner_a_typed_size_a_pixel_off_an_axis_goes_along_it` | 0.299277 | 0.299277 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::stay_tests::within_reach_of_the_last_corner_a_typed_size_goes_the_pointer_s_way` | 0.076274 | 0.076274 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::tests::a_corner_snapped_to_minus_zero_reads_as_zero` | 0.000036 | 0.000036 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::tests::a_line_closes_on_return_or_its_first_corner_and_backspace_retracts_one_corner` | 0.000044 | 0.000044 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::tests::escape_abandons_only_the_current_gesture_then_returns_to_pick` | 0.000028 | 0.000028 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::tests::line_status_uses_singular_for_the_first_corner` | 0.000019 | 0.000019 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::tests::path_fields_round_trip_arc_through_points_and_refuse_invalid_corners` | 0.000046 | 0.000046 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::tests::pick_chooses_the_nearest_boundary_inside_reach_and_clears_on_a_miss` | 0.000239 | 0.000239 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::tests::picking_an_imported_arc_uses_its_curve_and_stops_at_its_ends` | 0.000086 | 0.000086 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::tests::rectangle_size_accepts_decimal_commas_with_an_explicit_x` | 0.000029 | 0.000029 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::tests::rectangles_and_circles_follow_the_pointer_and_reject_zero_size` | 0.000030 | 0.000030 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::tests::snap_targets_include_centres_corners_arc_points_and_the_unfinished_line` | 0.000019 | 0.000019 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::tests::typed_sizes_preserve_a_bad_attempt_and_grow_towards_the_pointer` | 0.000027 | 0.000027 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::trial_tests::a_chain_that_snaps_at_every_corner_solves_one_edit_for_each_segment_and_one` | 1.019709 | 1.019709 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::trial_tests::a_clicked_chain_asks_one_more_inspection_for_each_tangent_line` | 0.001439 | 0.001439 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::trial_tests::a_close_whose_direction_a_typed_length_holds_trades_it_in_one_more_trial` | 0.000902 | 0.000902 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::trial_tests::a_line_leaving_a_held_arc_tangent_gets_no_horizontal_and_keeps_its_tangent` | 0.002701 | 0.002701 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::trial_tests::a_typed_chain_asks_a_fixed_few_inspections_whatever_its_length` | 0.133516 | 0.133516 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::trial_tests::the_cells_beside_a_tangent_joint_give_the_same_both_ways` | 0.002191 | 0.002191 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::trial_tests::the_reviewers_close_in_the_channel_solves_its_edit_twice_not_three_times` | 37.337734 | 37.337734 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_click_tests::a_click_with_text_that_cannot_be_read_makes_nothing_and_says_why` | 0.074769 | 0.074769 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_click_tests::a_rectangle_with_its_size_typed_says_and_lights_no_tie` | 0.146980 | 0.146980 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_click_tests::d1_a_double_click_with_50_typed_makes_the_50_and_ends_the_chain` | 0.072800 | 0.072800 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_click_tests::d3_escape_after_a_refused_click_empties_the_field_and_keeps_the_chain` | 0.071339 | 0.071339 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_click_tests::d3_escape_with_50_typed_empties_the_field_and_keeps_the_chain` | 0.074280 | 0.074280 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_click_tests::escape_with_the_field_empty_ends_the_chain_as_before` | 0.070986 | 0.070986 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_click_tests::f1_on_a_line_a_typed_length_says_and_lights_no_tie` | 0.142632 | 0.142632 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_click_tests::f1_on_a_point_a_typed_length_says_and_lights_no_tie` | 0.149598 | 0.149598 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_click_tests::f1_on_the_axis_a_typed_length_says_and_lights_no_tie` | 0.149845 | 0.149845 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_click_tests::f2_a_centre_rectangle_with_60_40_typed_says_and_draws_the_60_by_40_it_makes` | 0.148157 | 0.148157 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_click_tests::f2_a_rectangle_with_60_40_typed_says_and_draws_the_60_by_40_it_makes` | 0.145534 | 0.145534 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_click_tests::f3_a_click_with_50_typed_makes_the_50_and_empties_the_field` | 0.072000 | 0.072000 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_click_tests::where_a_typed_size_sets_aside_a_tie_the_status_says_so` | 0.859221 | 0.859221 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_line_tests::a_line_from_a_shared_corner_keeps_its_dimensions_when_resized_after_reopen` | 0.001137 | 0.001137 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_line_tests::a_typed_chain_keeps_independent_sizes_and_closes_with_a_typed_or_clicked_end` | 0.000235 | 0.000235 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_line_tests::a_typed_end_sizes_only_the_last_segment_and_preserves_a_failed_draft` | 0.000235 | 0.000235 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_line_tests::an_oblique_typed_line_after_an_arc_uses_the_arc_tangent` | 0.000320 | 0.000320 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_line_tests::clicking_after_a_refused_typed_size_does_not_add_a_dimension` | 0.000096 | 0.000096 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_line_tests::double_click_finishes_a_mixed_chain_at_its_last_corner` | 0.000084 | 0.000084 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_line_tests::returning_to_the_first_corner_closes_the_path_and_armed_arcs_keep_their_gesture` | 0.000126 | 0.000126 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_line_tests::the_typed_knob_has_four_drivers_and_its_third_length_resizes_the_outline` | 0.001117 | 0.001117 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_line_tests::typed_lines_commit_the_length_and_optional_heading_together` | 0.000282 | 0.000282 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::typed_line_tests::typed_rectangle_circle_and_slot_sizes_are_drivers_but_click_sizes_are_free` | 0.001980 | 0.001980 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::view_change_tests::a_change_of_the_view_under_a_still_pointer_makes_the_cue_again` | 0.282382 | 0.282382 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_tools::view_change_tests::the_pointer_leaves_the_last_click_where_the_view_no_longer_snaps_it_there` | 0.219214 | 0.219214 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_trim::tests::a_click_on_a_free_standing_point_trims_nothing` | 0.000567 | 0.000567 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_trim::tests::exits::while_trim_or_tangent_is_armed_the_next_click_is_theirs_or_the_status_says_they_ended` | 17.878210 | 17.878210 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_trim::tests::the_nearest_thing_is_the_one_clicked_whatever_its_kind` | 0.091029 | 0.012915 | 0.078114 | 30 | 30 | 30 | 0 | 0 | 30 | 0.08150 | 0.00000 | 0.00000 |
| `sketch_ui::picking::click_table::a_click_in_a_relation_tool_or_dimension_picks_what_select_picks_or_says_what_it_wants` | 14.115148 | 14.115148 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_ui::picking::tests::a_mirror_waits_for_seeds_and_accepts_an_ordinary_line_on_apply` | 0.059796 | 0.059796 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_ui::picking::tests::a_relation_uses_the_second_valid_pick_and_stays_ready_for_another_pair` | 0.058324 | 0.058324 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_ui::picking::tests::a_sketch_tool_left_for_a_feature_command_drops_its_picks` | 0.320178 | 0.320178 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_ui::picking::tests::alignment_applies_on_a_line_or_the_second_point_then_stays_ready` | 0.107930 | 0.107930 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_ui::picking::tests::convert_first_and_convert_after_picking_use_the_same_named_support_edges` | 0.057122 | 0.054859 | 0.002263 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00226 | 0.00000 | 0.00000 |
| `sketch_ui::picking::tests::fillet_first_rounds_four_corners_in_four_clicks_with_one_undo_each` | 0.057833 | 0.057833 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_ui::picking::tests::offset_click_copies_the_entire_outline_and_a_late_distance_is_applied_once` | 0.055170 | 0.055170 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_ui::picking::tests::sketch_copies_collect_ordered_picks_and_share_the_select_first_result` | 0.220792 | 0.220792 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_ui::picking::tests::sketch_relations_wait_for_missing_operands_and_match_selection_first` | 0.445604 | 0.445604 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `sketch_ui::picking::tests::trim_clicks_apply_immediately_and_each_undo_recovers_one_piece` | 0.058312 | 0.058312 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `state::selection::panel::tests::the_parts_panel_never_says_one_rows_count_of_holes` | 0.136784 | 0.006363 | 0.130421 | 28 | 28 | 28 | 0 | 0 | 28 | 0.10101 | 0.00000 | 0.00000 |
| `state::selection::words::tests::a_pick_whose_maker_is_not_known_is_named_by_its_part` | 0.000044 | 0.000044 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `state::tests::a_cut_far_from_its_origin_turns_about_the_same_built_bounds_as_its_view_handles` | 0.034972 | 0.003505 | 0.031466 | 1 | 1 | 0 | 0 | 0 | 0 | 0.03147 | 0.00000 | 0.00000 |
| `state::tests::a_dirty_close_requires_two_requests` | 0.000037 | 0.000037 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `state::tests::a_new_session_is_ready_to_pick_a_face` | 0.000017 | 0.000017 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `state::tests::a_reused_body_id_cannot_accept_an_older_jobs_result` | 0.000018 | 0.000018 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `state::tests::document_commands_wait_until_the_drag_group_is_released` | 0.000022 | 0.000022 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `state::tests::every_body_kind_turns_about_its_built_middle_and_sketches_have_no_handle` | 2.206263 | 0.076903 | 2.129360 | 17 | 17 | 15 | 0 | 0 | 4 | 2.13887 | 0.00000 | 0.00000 |
| `state::tests::hiding_a_selected_body_excludes_it_from_the_selection_and_select_all` | 0.000043 | 0.000043 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `state::tests::only_drawn_selected_bodies_turn_about_the_drawn_pivot` | 0.002286 | 0.000158 | 0.002129 | 1 | 1 | 1 | 0 | 0 | 1 | 0.00216 | 0.00000 | 0.00000 |
| `state::tests::only_the_immediately_repeated_discard_is_confirmed` | 0.000014 | 0.000014 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `state::tests::only_the_same_discard_can_confirm_and_only_the_face_picker_keeps_its_canvas_click` | 0.000019 | 0.000019 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `state::tests::returning_a_turn_to_its_start_preserves_the_exact_placement_and_redo` | 0.000022 | 0.000022 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `state::tests::selection_colour_and_visibility_report_the_object_affected` | 0.000019 | 0.000019 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::clocks::no_test_waits_on_a_literal_clock_outside_the_allowed_places` | 0.264214 | 0.264214 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::clocks::the_classifier_finds_each_kind_of_literal_clock_and_passes_a_wait_for_the_gate` | 0.000137 | 0.000137 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::deep_history_opens_through_the_window_controller_and_worker` | 0.214173 | 0.187407 | 0.026766 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.04583 |
| `tests::demo_lines::only_demo_passed_prints_the_agreed_line_and_every_demo_ends_with_it` | 0.005838 | 0.005838 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::demo_lines::the_classifier_finds_each_way_of_printing_a_pass` | 0.000023 | 0.000023 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::new_features::a_cut_from_a_plane_above_the_cover_is_answered_in_words_or_makes_its_row` | 90.778942 | 0.447423 | 90.331519 | 351 | 84 | 349 | 66 | 0 | 308 | 81.76801 | 0.00911 | 0.00752 |
| `tests::new_features::a_mirror_of_a_hole_on_the_cover_makes_its_row` | 36.038153 | 0.173926 | 35.864228 | 171 | 25 | 169 | 36 | 0 | 155 | 31.57634 | 0.00480 | 0.00313 |
| `tests::new_features::a_new_hole_on_the_vented_cover_makes_its_row_and_ends_exact` | 39.445879 | 0.251422 | 39.194457 | 159 | 13 | 157 | 90 | 0 | 154 | 36.02245 | 29.66421 | 0.00437 |
| `tests::new_features::new_hole_cut_and_mirror_rows_report_the_exact_build_before_the_first_reply` | 0.182633 | 0.180457 | 0.002177 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::new_features::the_panel_rebuild_button_restarts_the_build_without_editing_the_document` | 0.064421 | 0.063506 | 0.000915 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::seam::replace_reference_asks_the_document_which_part_a_face_belongs_to` | 0.000083 | 0.000083 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::seam::the_guard_catches_a_name_read_in_each_way_code_would_write_it` | 0.000108 | 0.000108 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::seam::the_guard_distinguishes_lookup_and_parsing_from_drawing_and_display_text` | 0.000058 | 0.000058 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::seam::the_window_asks_the_engine_for_pick_meaning` | 0.052644 | 0.052644 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::sources::comments_go_and_strings_stay` | 0.000022 | 0.000022 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::sources::selection_fields::access::attempts::a_new_public_mutable_accessor_in_the_module_is_refused` | 0.000195 | 0.000195 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::sources::selection_fields::access::attempts::a_unit_result_cannot_copy_the_tools_rows_via_the_selection_writer` | 0.000065 | 0.000065 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::sources::selection_fields::access::attempts::a_unit_result_cannot_write_the_tools_picks_into_the_selection` | 0.000059 | 0.000059 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::sources::selection_fields::access::attempts::a_visit_cannot_expose_operands_to_destructuring` | 0.000083 | 0.000083 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::sources::selection_fields::access::attempts::copying_a_visits_operands_past_inputs_is_refused` | 0.000072 | 0.000072 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::sources::selection_fields::access::attempts::copying_the_persons_rows_past_inputs_is_refused` | 0.000081 | 0.000081 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::sources::the_walk_reads_every_folder_of_tests` | 0.035627 | 0.035627 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::temp_places::a_child_process_never_removes_its_parents_folder` | 0.078470 | 0.078470 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::temp_places::a_failing_test_still_removes_its_folder` | 0.000968 | 0.000968 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::temp_places::a_name_left_by_an_earlier_run_is_passed_over_and_left_as_it_was` | 0.092002 | 0.092002 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::temp_places::a_place_removes_only_the_folder_it_made` | 0.002340 | 0.002340 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::temp_places::an_old_place_never_removes_the_folder_of_a_later_one` | 0.001133 | 0.001133 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::temp_places::no_test_names_a_place_in_the_temporary_directory_itself` | 0.423517 | 0.423517 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::temp_places::the_classifier_finds_each_form_of_a_temporary_place_and_passes_the_look_alikes` | 0.000143 | 0.000143 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::window::a_double_click_edits_an_owned_sketch_and_backspace_removes_only_its_picked_outline` | 0.067351 | 0.067351 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::window::alt_return_closes_the_outline_at_the_free_coordinates` | 0.071982 | 0.071982 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::window::alt_return_in_the_size_field_completes_a_free_rectangle` | 0.067183 | 0.067183 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::window::back_bottom_and_left_are_available_on_the_standard_view_toolbar` | 0.065324 | 0.065324 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tests::window::the_section_strip_follows_both_sets_of_toolbar_rows` | 0.068921 | 0.068921 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tree_menu::tests::a_face_an_edge_a_feature_and_empty_space_offer_their_own_commands` | 0.000052 | 0.000052 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tree_menu::tests::a_part_whose_build_was_given_up_for_time_offers_rebuild_and_says_why_on_its_row` | 0.000055 | 0.000055 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tree_menu::tests::a_refused_menu_selection_cannot_apply_the_command_to_a_different_row` | 0.000073 | 0.000073 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tree_menu::tests::ctrl_b_rebuilds_the_selected_rows_part_or_every_part` | 0.070673 | 0.070673 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `tree_menu::tests::selecting_other_uses_the_chosen_body_and_rejects_a_list_if_its_displayed_mesh_changed` | 0.073638 | 0.068821 | 0.004817 | 2 | 2 | 2 | 0 | 0 | 2 | 0.00491 | 0.00000 | 0.00000 |
| `visit::tests::a_build_on_the_worker_outlives_the_visit_that_asked_for_it` | 0.262372 | 0.156721 | 0.105651 | 5 | 5 | 5 | 0 | 0 | 3 | 0.08806 | 0.00000 | 0.00000 |
| `visit::tests::body_timing::a_finish_refusal_with_a_kernel_status_fails_the_timing_table` | 0.000033 | 0.000033 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `visit::tests::body_timing::every_visit_tool_on_a_measured_body_has_one_saved_outcome_and_settled_receipt` | 1,428.698999 | 0.000197 | 1,428.698802 | 13677 | 5315 | 13497 | 6192 | 0 | 13263 | 583.54232 | 270.49077 | 0.00000 |
| `visit::tests::body_timing::the_timing_table_presses_tools_on_each_measured_state` | 1.919979 | 0.031628 | 1.888351 | 50 | 50 | 50 | 0 | 0 | 41 | 1.83934 | 0.00000 | 0.00000 |
| `visit::tests::boolean_delete::a_boolean_tool_face_names_its_row_and_every_row_that_would_go` | 24.160276 | 5.288975 | 18.871301 | 9 | 9 | 9 | 0 | 0 | 0 | 14.64282 | 0.00000 | 0.00000 |
| `visit::tests::every_pattern_question_the_window_opens_is_in_the_visit_tables` | 0.201166 | 0.198752 | 0.002415 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `visit::tests::every_tool_at_every_stage_left_by_every_exit_leaves_only_what_the_person_selected` | 225.985079 | 210.891188 | 15.093891 | 580 | 565 | 444 | 9 | 0 | 441 | 13.75786 | 0.03018 | 0.60293 |
| `visit::tests::face_fields::selecting_a_face_replaces_each_properties_row_for_delete_and_field_return` | 3.118985 | 2.143226 | 0.975759 | 18 | 18 | 18 | 0 | 0 | 17 | 0.96399 | 0.00000 | 0.00000 |
| `visit::tests::face_fields::the_end_fields_face_belongs_to_its_visit_by_every_exit` | 12.157215 | 9.593048 | 2.564167 | 68 | 68 | 68 | 0 | 0 | 67 | 2.46536 | 0.00000 | 0.02459 |
| `visit::tests::field_returns::a_properties_return_leaves_each_picker_with_its_selection_and_the_saved_edit` | 1.380126 | 1.319207 | 0.060919 | 2 | 2 | 2 | 0 | 0 | 1 | 0.05861 | 0.00000 | 0.00000 |
| `visit::tests::history_delete::undo_and_redo_of_each_creation_name_exactly_what_the_next_delete_can_remove` | 13.347381 | 12.177024 | 1.170357 | 100 | 100 | 100 | 0 | 0 | 100 | 0.24079 | 0.00000 | 0.00000 |
| `visit::tests::menus::every_row_and_face_menu_command_runs_on_its_menu_target_after_leaving_each_tool` | 412.650629 | 392.659903 | 19.990726 | 1741 | 1741 | 1711 | 0 | 0 | 1709 | 12.87302 | 0.00000 | 0.00000 |
| `visit::tests::operands::a_face_and_a_row_on_the_same_body_remain_distinct_in_pick_order` | 0.140152 | 0.139902 | 0.000250 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `visit::tests::operands::a_second_sketch_or_a_drilling_body_can_be_picked_from_an_open_sketch` | 0.205025 | 0.202237 | 0.002788 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `visit::tests::question_escape::escape_cancels_a_question_at_its_origin_and_leaves_an_open_sketch_in_edit` | 1.142235 | 1.139446 | 0.002788 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `visit::tests::receipts::deleting_an_unused_sketch_names_its_kind` | 0.150562 | 0.150297 | 0.000266 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `visit::tests::receipts::dimension_receipt_names_the_feature_it_opens` | 0.151092 | 0.150785 | 0.000307 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `visit::tests::receipts::each_delete_leaves_nothing_for_a_second_delete` | 0.388690 | 0.387912 | 0.000779 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `visit::tests::repairs::a_repair_tells_its_order_and_a_single_reference_finishes_at_the_click` | 0.080815 | 0.080491 | 0.000324 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `visit::tests::repairs::counts_and_lengths_name_the_recipient_of_the_click` | 0.081517 | 0.081392 | 0.000125 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `visit::tests::repairs::the_failed_hole_reason_and_panel_offer_its_repair_before_a_click` | 0.084192 | 0.077497 | 0.006695 | 3 | 1 | 3 | 0 | 0 | 3 | 0.00634 | 0.00000 | 0.00000 |
| `visit::tests::repairs::the_replacement_finishes_at_one_click_or_with_either_multi_pick_submit` | 1.146464 | 1.030193 | 0.116271 | 20 | 20 | 20 | 0 | 0 | 20 | 0.07800 | 0.00000 | 0.00000 |
| `visit::tests::replacing_the_document_drops_the_visit_even_when_row_ids_coincide` | 0.082277 | 0.082125 | 0.000152 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `worker_failures::tests::a_dead_feature_worker_fails_its_command_and_the_next_command_builds` | 0.463889 | 0.368491 | 0.095398 | 5 | 5 | 5 | 0 | 0 | 5 | 0.01262 | 0.00000 | 0.00000 |
| `worker_failures::tests::a_dead_history_worker_releases_the_repair_preview_and_a_new_edit_retries` | 3.559123 | 1.387189 | 2.171933 | 6 | 2 | 3 | 0 | 0 | 2 | 2.17090 | 0.00000 | 0.00000 |
| `worker_failures::tests::a_file_job_panic_reaches_the_status_and_releases_the_next_file_job` | 0.081515 | 0.081373 | 0.000141 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00015 |
| `worker_failures::tests::a_repair_preview_panic_can_be_retried_on_the_next_geometry_request` | 0.125413 | 0.095940 | 0.029474 | 5 | 2 | 1 | 0 | 0 | 1 | 0.02877 | 0.00000 | 0.00000 |
| `working_files::tests::a_failed_copy_warns_once_retries_and_keeps_the_window_editable` | 0.091113 | 0.088776 | 0.002337 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::a_held_copy_whose_writer_has_gone_is_a_copy_not_written` | 0.090189 | 0.087835 | 0.002354 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::a_held_quit_after_its_recovery_folder_went_missing_says_it_loses_the_changes_since_the_save` | 0.096355 | 0.090356 | 0.006000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00522 |
| `working_files::tests::a_held_quit_of_a_never_saved_document_without_a_usable_data_folder_says_it_loses_the_document` | 0.079593 | 0.079350 | 0.000242 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::a_held_quit_or_close_brings_the_recovery_copy_up_to_date_and_a_second_quit_keeps_it` | 0.157691 | 0.151548 | 0.006143 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::a_held_quit_or_close_whose_copy_is_written_says_so_and_a_second_request_ends_with_it_kept` | 0.160486 | 0.155933 | 0.004553 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::a_held_quit_whose_recovery_copy_cannot_be_written_says_so_before_a_second_quit` | 0.080916 | 0.078573 | 0.002343 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::a_held_quit_with_no_unsaved_change_or_no_recovery_says_what_it_loses` | 0.163191 | 0.159937 | 0.003255 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00336 |
| `working_files::tests::a_held_recent_list_does_not_delay_a_recovery_copy` | 0.086270 | 0.083082 | 0.003188 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::a_normal_mac_launch_uses_application_support_and_an_override_wins` | 0.000728 | 0.000728 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::a_recent_list_that_cannot_be_written_is_reported_once_until_it_works_again` | 0.080581 | 0.079286 | 0.001296 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::a_recovered_planned_path_never_replaces_a_file_that_appeared_during_the_outage` | 0.165877 | 0.161740 | 0.004137 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00307 |
| `working_files::tests::a_recovery_copy_keeps_the_committed_name_while_its_field_keeps_the_draft` | 0.085922 | 0.082776 | 0.003146 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::a_save_acknowledging_an_older_revision_keeps_later_edits_at_the_new_destination` | 0.097321 | 0.089786 | 0.007534 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00595 |
| `working_files::tests::a_save_that_answers_between_the_two_quits_closes_with_the_file_written` | 0.086096 | 0.079932 | 0.006165 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00090 |
| `working_files::tests::a_second_quit_during_a_save_that_never_replies_ends_at_once_and_keeps_the_copy` | 0.078817 | 0.076147 | 0.002670 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::a_second_quit_while_the_copy_is_written_stays_to_say_it_failed_and_a_third_ends` | 0.085506 | 0.082708 | 0.002798 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::a_second_quit_while_the_copy_is_written_waits_for_it_and_then_ends` | 0.083321 | 0.080922 | 0.002399 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::a_second_save_waits_for_confirmation_and_can_write_the_later_revision` | 0.096290 | 0.093003 | 0.003287 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.01510 |
| `working_files::tests::a_working_file_goes_when_its_writer_has_ended_and_never_while_it_lives` | 0.003710 | 0.003710 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::an_in_progress_chain_recovers_its_completed_segments_without_committing_the_live_sketch` | 0.083208 | 0.081079 | 0.002129 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::an_unreadable_native_file_still_offers_its_recovery_under_a_step_suffix` | 0.520920 | 0.493477 | 0.027443 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.04222 |
| `working_files::tests::new_needs_confirmation_and_retires_only_its_own_copy` | 0.151757 | 0.147302 | 0.004455 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::once_solid_is_ending_the_recent_list_is_not_begun_again_and_leaves_no_working_file` | 0.002311 | 0.002311 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::open_import_and_reload_retire_the_old_copy_only_after_the_replacement_arrives` | 0.243594 | 0.230311 | 0.013284 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00730 |
| `working_files::tests::quit_of_a_saved_document_does_not_wait_for_a_held_recent_list` | 0.088283 | 0.086227 | 0.002056 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00807 |
| `working_files::tests::rebuilds_and_selection_do_not_write_and_undo_to_clean_suspends_the_old_offer` | 0.078313 | 0.076156 | 0.002157 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::recovered_untitled_save_uses_the_picker_reply_and_retires_only_after_publication` | 0.164424 | 0.157741 | 0.006683 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00245 |
| `working_files::tests::recovery_preserves_the_original_save_guard_and_cancelled_or_failed_operations` | 0.163273 | 0.156853 | 0.006420 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00294 |
| `working_files::tests::recovery_remembers_the_planned_target_of_a_dangling_link` | 0.304267 | 0.293616 | 0.010652 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00231 |
| `working_files::tests::remote_defaults_never_enable_personal_storage` | 0.000443 | 0.000443 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::shutdown_acknowledges_only_the_revision_that_reached_disk` | 0.162008 | 0.150890 | 0.011119 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::shutdown_keeps_the_recovery_copy_after_a_file_worker_panic` | 0.076307 | 0.074139 | 0.002168 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::shutdown_keeps_the_recovery_copy_after_a_write_error` | 0.079020 | 0.077268 | 0.001752 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::shutdown_keeps_the_recovery_copy_after_disconnection` | 0.082479 | 0.080802 | 0.001677 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::shutdown_keeps_the_recovery_copy_when_save_needs_another_decision` | 0.082433 | 0.080070 | 0.002363 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::shutdown_waits_for_the_last_recovery_copy_behind_a_slow_queue` | 0.282784 | 0.081028 | 0.201756 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::the_working_files_of_an_unclean_end_go_once_its_recovery_is_answered` | 0.208631 | 0.204932 | 0.003698 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::two_windows_with_unsaved_work_each_say_what_became_of_their_own_copy` | 0.148846 | 0.145198 | 0.003648 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `working_files::tests::window_tests_leave_inherited_working_files_alone` | 0.073961 | 0.073961 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |

## Ignored main tests measured separately

| Test | CPU s | Test s | Children s | Calls | No doc | OK | Repeat | Error repeat | Recipe repeat | Exact s | Repeat s | Poll s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `combine::time_row_selection_and_one_box_edit` | 0.507959 | 0.507959 | 0.000000 | 0 | 0 | 0 | 0 | 0 | 0 | 0.00000 | 0.00000 | 0.00000 |
| `parts::replacements::time_bracket_replacement_with_a_picked_face_and_edge_and_section` | 1.360058 | 0.177057 | 1.183001 | 1 | 1 | 1 | 0 | 0 | 0 | 1.12785 | 0.00000 | 0.00000 |

## Reproduction and records

The feature is off by default. The macOS spawn hook requires the unstable Rust API on the installed toolchain. The run scoped the compiler opt-in to the solid crate. Point D at a fresh private report directory and create its full, data and locks subdirectories before running. Cargo's configured runner sets the test hang limit. The feature-off comparison omits both the feature and the compiler opt-in.

```sh
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 MAKEPAD_HIDE_WINDOWS=1
export RUSTC_BOOTSTRAP=solid SOLID_TESTTIME="$D/full"
export SOLID_DATA_DIR="$D/data" SOLID_LOCK_DIR="$D/locks"
/usr/bin/time -p cargo test --release --offline -p solid --features testtime
```

The folder contains `clean.txt`, the three test lists, `full.head`, `full.dates`, `full.txt`, `full.time`, `full.exit`, process files in `full/`, `pairs.txt`, `reverse/pairs.txt`, the individual run outputs, `visit.diff`, `visit.txt`, `read.py` and `make_table.py`. T rows are thread totals. Q rows are Makepad budget reports. B rows carry entry, completion, CPU, fixture, origin, document, rollback, body ID, input, outcome and signature. S rows mark fixture spans and C rows give selected cell counts. One intermediate feature build failed because an existing local binding shadowed the new timer. Renaming the timer fixed it before the whole run. The release build warned about the existing unused row_notes method.

No stage 2 change, rule-out run, separate window session, full demo or volume gate, standalone model or engine suite, or unrestricted run. The crate's integration tests included their own CLI checks.
