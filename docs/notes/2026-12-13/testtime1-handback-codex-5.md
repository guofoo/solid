# `testtime1`, stage 3 continued: the hand-back (Codex), 2026-12-13: stopped under N-285, not merged

The engineer's final message, word for word, as it reached the architect at 09:31 (the run continued from 07:09 on the ruling of decision N-285; head `7f320e3e`, unchanged). Its report file follows the message. What followed: decision N-291.

---

**STOP under N-285.** Even an unlimited store could save at most 2,573.18 CPU seconds (19.40%), below the required 4,422.23 seconds.

| Count | Status modules | Rest |
|---|---:|---:|
| Eligible requests | 43,482 | 3,665 |
| Distinct keys | 39,604 | 1,999 |
| Repeats | 3,878 | 1,666 |
| Repeat CPU seconds | 2,558.65 | 339.96 |

The most frequent 1,000, 4,000 and 16,000 keys each account for 100% of repeat CPU in both runs. Only 253 status keys repeat.

The decisive finding is that **39,056 eligible status requests containing `SketchSource` all had distinct keys**, consuming 6,302.37 CPU seconds. Their recipes include document-specific revisions. Stage 2 counted internal exact calls.

A simulated 1 GB LRU store saves 2,557.53 CPU seconds. No bound was implemented.

Both fresh counts passed.

| Scope | Passed | CPU s | Real s | Peak RSS |
|---|---:|---:|---:|---:|
| Status | 70 | 13,535.77 | 6,856.64 | 2.14 GB |
| Rest | 1,109 | 5,633.22 | 1,224.51 | 4.14 GB |

The earlier status off run used 13,266.68 CPU seconds. No revised comparison, notice-difference count, remembering run, paired rule-outs, replay test, model tests, demos or volumes were run. The count failed the threshold before those steps.

[Updated report and evidence](</private/tmp/claude-501/s/283008210176/scratchpad/codex/testtime1/s3/report.md>)

Head `7f320e3e` unchanged. Tree clean, nothing running. **Do not merge.**

---

## Its report file (`scratchpad/codex/testtime1/s3/report.md`)

# Stage 3 · testtime1

Review AU read and branch fast-forwarded to e24ea4db. Release baseline built at the worktree path and saved to base-solid. Plain test names saved to base-names.txt. Stable rustc 1.100.0.

The proposed unit is a complete root or nested display refinement. All attempts inside a fresh refinement retain their original shared allowance. History evaluation, previews and commands stay live. Comparison precedes any use of the store.

## Refreshflake cell

The first Sketch 4 probe passed with memory off in the worktree (cell-off.txt) **and also passed with the guard removed** (turn-probe.txt). The raw nested failure was queued, but checking the final failure map alone misses the guard. State::accept_measure has another history check. The revised cell also inspects the actual rows passed on by the window in the take that installed the part's history. Its input is the bracket after the 15 mm chamfer edit. It checks the queued error, the history coverage, the window's list, the failure map and the final words and tree. The earlier eleven orders remain.

With AU_FAULT_TURN set and memory off, the revised cell failed after all eleven prior orders had passed, on the stale reply for Sketch 4, “A 15 mm chamfer needs 15 mm.” (turn-probe2.txt). All planted faults are confined to the private au copy. Removed the unneeded per-history-part test wake. The worker's completion notice remains.

## What is stored

The app test binary supplies the JSON bytes of the document, rollback, root/nested role, revision and body. The worker adds its two CPU allowances, the complete recipe and previous pick hints including support recipes and signed zero, and checks the structured solid, hints and preview result for equality. The diagnostic text is used in addition to structural equality because SketchSource equality omits its recipe. STEP inputs have abbreviated text and lazy evaluation, and legacy picks have writable observations. Both, and NaN inputs, bypass the table. Only accepted current generations of exact display refinements are admitted. No command builds, history evaluations, previews, exchanges, retired workers, stale generations, errors, approximations, sketch errors or timeouts are stored. The live computation shares its original budget through all subcalls. A notice is replayed through the worker's original retry queue and wake before the final reply. The ordinary generation check and all answer gates remain in place.

Every stored answer and every hit is an independent Mesh, also for hole_command_input. Its two OnceLocks, approximation and extrusion_next_faces, are copied, and the next-surface slice, projected geometry, edges, face fill, makers and immutable recipe data may share read-only allocations. No cached Arc<Mesh> is published to exact::kept or inserted into the engine's meshes. A weak entry in kept cannot be prolonged by the snapshot. A hit does not seed the engine's sub-build caches. Previous hints are copied, checked on entry, and updated by the original worker after the generation check.

One process-local mutex protects up to 4,096 entries, 128 MiB of key text and 32 million geometry elements (positions, source positions, normals, indices, edges, face and edge mappings, including preview and nested input). These are admission limits, not an RSS limit. On overflow the worker builds and declines admission. A race between first builds also compares the second to finish. Comparison checks all Mesh fields by value, including geometry, names, bounds, volume, attributes and lazy state, and the retry notice. A mismatch prints both and exits 101. The release gate runs compare. The testtime feature was not used.

## Same-path program check

Builds of e24ea4db and 7f320e3e at target/release/solid both measure 101,409,272 bytes. An initial refactor changed code layout, so the final lookup is inside refine_body and its argument is conditional. sections.txt and bytes.txt compare the final images. Header 16 bytes, link-edit 6,366, data constants 96 in 95 words (source-line shifts), executable text 2 bytes in one movz immediate 639 → 643. All other file-backed sections match. Neither image contains SOLID_TEST_EXACT, test_memory, app-test-memory or the two mismatch labels. Unchanged list by cmp, 1,183 test names including 1,174 in the main binary. Stable release engine tests with the dev feature and compare mode, 11 passed (engine-compare.txt). No RUSTC_BOOTSTRAP.

Measurements use measures.sh, warmed cargo test --release --offline -p solid with --show-output and the three positive filters or their three skips. The release script runs the compare variant. The optional evidence stream contains literal status and captions, keyed by test and interval. Each interval ends with one settled record. Whole and late sketch fix the complete releases. InTurn, Cut, HistoriesFirst and the long-build loop can select messages that happen to be available. They are tabulated separately. One run of ungated takes cannot demonstrate that a transient is impossible.

The off run passed all 70 status tests in 5,097.62 real seconds, 13,131.80 user plus 134.88 system = 13,266.68 CPU seconds. Peak RSS 2,064,465,920 bytes. Its 6,970 settled records have SHA-256 2375bfca59b16a91235f428b2eef46ee5b3d6f8322d2fa46dd0af7771e41e757 in off-settled.tsv. The extra two records relative to the old table are from the new cell. By 06:21 the comparison store had refused new admissions at its size limit. The counts below distinguish that from checking a repeat.

## HOLD at 7f320e3e · 07:05:06 PST by date

**Comparison stopped on the first differing notice. No answer was reused.** The status comparison passed. The remaining app comparison exited 101 at rest-compare.err lines 2351–2354. The main harness had printed 1,040 successes and no test assertion failure. There is no final pass count for that run.

The three original records are [request.txt](request.txt), [first.txt](first.txt) and [fresh.txt](fresh.txt). The request matches the fixture in app/src/visit/tests/body_timing.rs (Pocket tool and the right face at [40, 10, 12]). The running test shown in stdout is every_visit_tool_on_a_measured_body_has_one_saved_outcome_and_settled_receipt. The worker record does not independently record the caller's test name. The input is the cut box, two points, Hole 1, Shell 1, thickness 2 mm. Root 6, revision 2, no rollback, first allowance 5 CPU s, limit 120 CPU s, same document, recipe, preview and pick hints.

| Answer | still_building | Final | Volume mm³ | Area mm² |
|---|---|---|---:|---:|
| First | yes | exact | 20108.47891858697 | 20335.912547936186 |
| Fresh | no | exact | 20108.47891858697 | 20335.912547936186 |

The mismatch predicate short-circuits on the notice. I compared the two saved mesh dumps separately (answers.py, answers.txt). All 55 fields match after ordering only map and set entries in item_frames, incomplete_reference_faces, measure_trims, makers and surface_axes. No float rounding or geometry tolerance. Bounds, face and edge names, triangles, fitted values, volume and centre match. The first computation observed the first allowance at a budget check, the second did not. The dumps cannot tell whether worker-local reuse, CPU cost or the timing of checks caused that difference. They demonstrate that replaying the first notice is not guaranteed to reproduce a fresh computation. No change to the key or workaround was made.

## Measurements to the stop

All times in seconds from /usr/bin/time -lp, RSS in bytes. Four build jobs and four test threads. See before-times.txt, metrics.txt, and the .out and .err files.

| Scope | Result | Real | User | System | CPU | Peak RSS | Stored | Equal repeats | Different | Capacity bypass |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Status off | 70 passed | 5097.62 | 13131.80 | 134.88 | 13266.68 | 2064465920 | 0 | 0 | — | — |
| Status compare | 70 passed | 5973.24 | 13386.62 | 160.57 | 13547.19 | 3261071360 | 1566 | 1652 | 0 | 40236 |
| Rest compare | incomplete, exit 101 | 648.89 | 2607.21 | 136.30 | 2743.51 | 5123784704 | 1194 | 169 | 1 | 0 |

1,822 comparisons in total, 1,821 equal and one different. These are complete eligible worker refinements, not individual kernel attempts. The bound prevented 40,236 admissions, so these comparisons do not cover every repeat counted in stage 2. No successful comparison had a notice. 18 status and 16 other first admissions did.

## Observations through the stop

The full per-test records, including every differing pair, are beside this report (compare.py, before-results.txt, off-*.tsv, compare-*.tsv and compare-vs-off-*.txt).

* Of 6,970 settlements in each run, 6,969 matched. The first settlement of health_table::the_cost_of_one_edit_of_a_thirty_row_part is AU's Hole 29 case. Off reported “The hole axis no longer meets the body” and marked it failed. Compare reported “Exact geometry timed out” and marked it “failed: out of CPU time”. Both showed Hole 28. Neither answer was served from memory. The two digests are in before-results.txt.
* All 663 Whole samples and the two samples of the new cell match in sequence. All 78 Cut samples also match. HistoriesFirst differs in one test of seven (the_status_counts_the_waiting_rows_in_every_order), where the nested drain takes whatever is ready. InTurn differs in 22 tests of 27 and the long loop in two of twelve. The raw records show which states and where. Neither run used remembered answers.
* In ungated changing takes, counting distinct test, interval, status and caption tuples, 1,293 were unique to off and 1,667 unique to compare. This is a single pair of fresh-build runs, not evidence of what remembering would hide.

## Not run after the stop

No remembering runs, no off run of the rest, no on/off equivalence or RSS comparison. The revised guard-out probe failed on content with memory off. Its on run and the paired STATUS1_OUT_CLASS, EVERY_PART, TRUE_CLAIM, EDIT_COMPOSE, OWN_COUNT, SHORT_HEALTH, HOLD, both N-201 and AU passing-state rule-outs were not run. The replay branch of the engine test has not run. No model tests, full workspace suite, demos, volumes or app launch. The default test mode in this branch is remember as requested, but the condition for use failed. Do not merge this head pending the architect's ruling.

## N-285 continuation · count before changing the store

Started on testtime1 at 7f320e3e after reading N-285. The prior Shell 1 pair has no record of worker-local kernel cache hits, so the reason the second computation was quicker is unknown. Its mesh fields match. The notice depends on CPU spent.

The count is a private git archive of that head in count/, instrumented by count.py and run by count.sh. It uses the ordinary stable release harness with four build jobs and four test threads. No lookup, answer retention, comparison or replay takes place. The prior key, preview check inputs and acceptance criteria are unchanged. Count records come from current generations of successful exact display refinements, including root and nested requests. The first allowance is tested both by the worker's real notification and independently by the final spent CPU. The eligible population excludes either indicator of a long build. Long successes are recorded separately for the upper bound. The cost is WorkTime spent at the end of the refinement budget, charging the coordinator and the kernel worker together. It excludes the measurement copies and key construction.

Each COUNT line contains the two domain-separated 64-bit hashes of the full Key together, CPU ns, answer bytes, other entry bytes, start and completion event numbers, past-first flag, notice flag, nested flag, body, job revision, SketchSource presence and document hash. The byte probes measure the net allocation requests for a temporary private answer clone and for copied input data on this thread. Other entry bytes include key text and fixed structs. Neither number includes allocator rounding, table buckets or shared Arc payloads retained without a new allocation. The clone is discarded immediately. These sizes estimate incremental storage, not RSS.

Key hashes index the same fields as the store, including the full document, rollback, role, body, revision, allowances, recipe and pick hints. No input or mesh is held to do the store's additional structural equality check. A hash collision or a different preview under an equal key would therefore overcount, never undercount, potential hits. For the stop decision even overlapping requests can be credited as repeats. This is deliberately generous to the memory.

### STOP at the N-285 cost threshold · 2026-12-13

The first private count build failed because the engine forbids unsafe code. The allocator proxy was moved into the private cfg(test) app harness (meter.py), retaining the engine's prohibition. The probe compiled and both suites passed. The meter forwards to System, counting allocation layout sizes during a clone only. No probe source was added to the branch. All commands used four build and four test threads. Times below are from date and /usr/bin/time -lp (count-times.txt).

| Fresh count | Result | Time PST | Real s | User s | System s | CPU s | Peak RSS bytes |
|---|---|---|---:|---:|---:|---:|---:|
| Three status modules | 70 passed | 07:15:54–09:10:10 | 6,856.64 | 13,409.65 | 126.12 | 13,535.77 | 2,139,979,776 |
| Rest | 1,109 passed, 4 ignored | 09:10:10–09:30:35 | 1,224.51 | 5,436.92 | 196.30 | 5,633.22 | 4,140,531,712 |

| Scope | Exact successes counted | Over first allowance | Eligible | Distinct eligible keys | Keys repeating | Repeats | CPU s in repeats |
|---|---:|---:|---:|---:|---:|---:|---:|
| Status | 43,691 | 209 | 43,482 | 39,604 | 253 | 3,878 | 2,558.6475 |
| Rest | 3,685 | 20 | 3,665 | 1,999 | 738 | 1,666 | 339.9616 |

| Top keys by frequency | Status repeat CPU s | Rest repeat CPU s |
|---:|---:|---:|
| 1,000 | 2,558.6475 (100%) | 339.9616 (100%) |
| 4,000 | 2,558.6475 (100%) | 339.9616 (100%) |
| 16,000 | 2,558.6475 (100%) | 339.9616 (100%) |

The measured status repeats cost 18.903% of this count run, or 19.286% of the preceding plain off run. Every status request taking longer than the first allowance had a unique key. There were no long successes matching a short success in either scope. Even allowing a free lookup, no evictions, all overlapping hits and the cheapest occurrence of every key as the sole compulsory build gives only **2,573.1843 CPU seconds** in the status modules. That is 19.396% of the earlier 13,266.68 CPU seconds off. The required third is 4,422.23 seconds off or 4,511.92 seconds against the fresh count. No store bound can meet it under this key.

Stage 2 counted internal exact calls. Here the unit is the complete refinement the test worker can answer, with every input retained. Of the 43,482 eligible status refinements, 39,056 contain SketchSource. All 39,056 had distinct keys and cost 6,302.3727 CPU seconds. The recipe includes the source document revision (crates/model/src/document/attachment.rs), which is unique across documents (crates/model/src/document.rs, Document::revision). Uniqueness is observed for this population. The count does not isolate which field distinguishes every pair. The remaining 4,426 refinements accounted for all repeats. Root repeats cost 2,477.5720 CPU seconds and nested repeats 81.0754.

The first answers for distinct eligible status keys would allocate 7,704,318,231 bytes of private clones plus an estimated 2,160,234,119 bytes for inputs and keys. For the rest these are 349,040,561 and 83,084,590 bytes. An offline LRU simulation from start and finish events (spread.txt) credits 2,557.5281 CPU seconds under a 1,000,000,000-byte entry budget and 2,558.0297 seconds without evictions. Simulations use the fresh schedule and cost estimates. They are not measurements of memory-on RSS. The 12 GB process bound is moot given the CPU ceiling. No store limit was selected or implemented.

Data are in count-status.err and count-rest.err, with per-key tables keys-status.tsv and keys-rest.tsv. spread.py and ceiling.py produced spread.txt and ceiling.txt. The prior hold's measurements above remain separate. The 209 and 20 long notices are counts of fresh successes, not comparison differences. No revised comparison was run.

Per N-285 stop here. No change to admission, notice handling, comparison, gate, or eviction was made. No new comparison or remembering runs, record comparison, paired rule-outs, replay test, model tests, demos or volumes. No app launch. The unmerged 7f320e3e still has the old default and notice behavior. Do not merge. No changes in the worktree.

