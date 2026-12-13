# `testtime1`, stage 3: the hold (Codex), 2026-12-13

The engineer's final message and its report, word for word, as they reached the architect at 07:06 (the stage ran from 03:28; head `7f320e3e`, not merged). The message it answers: `testtime1-codex-followup-3.txt`. What followed: decision N-285 and `testtime1-codex-followup-4.txt`. Its folder is `scratchpad/codex/testtime1/s3/` in the session folder (cleared by a reboot); the request and the two answers of the differing pair are too large to keep here and are described in the report.

---

## The final message

**HOLD — comparison found one difference.** No remembered answer was served. Head `7f320e3e`, worktree clean, nothing running.

The identical request for Shell 1, root 6, revision 2, returned two exact meshes. All 55 mesh fields matched, including volume 20,108.47891858697 mm³. **The first build sent `still_building`; the fresh build did not.** Replaying the first answer would change the worker’s messages.

[Request](</private/tmp/claude-501/s/283008210176/scratchpad/codex/testtime1/s3/request.txt>) · [First answer](</private/tmp/claude-501/s/283008210176/scratchpad/codex/testtime1/s3/first.txt>) · [Fresh answer](</private/tmp/claude-501/s/283008210176/scratchpad/codex/testtime1/s3/fresh.txt>)

| Run | Passed | CPU s | Real s |
|---|---:|---:|---:|
| Status off | 70 | 13,266.68 | 5,097.62 |
| Status comparing | 70 | 13,547.19 | 5,973.24 |
| Rest comparing | Incomplete | 2,743.51 | 648.89 |

1,822 repeats compared, 1,821 equal. The bound declined 40,236 admissions.

The key includes document bytes, rollback, worker role, revision, body, allowances, recipe, hints and preview. STEP, legacy picks, errors, approximations, timeouts and stale generations are excluded. The store is process-local and hands out independent meshes.

Stable tests retained all 1,183 names. Eleven engine tests passed. Release executable code differed only in one line-number immediate. The gate selects compare.

6,969 of 6,970 settlements matched. Hole 29 gave its real error versus timeout. All 663 fixed Whole observations matched. The new Sketch 4 cell caught the removed guard with memory off. `part_ready` was removed.

Per the stop instruction, remembering, paired rule-outs, remaining comparisons and model tests were not run. No demos or volumes.

[Full report and evidence](</private/tmp/claude-501/s/283008210176/scratchpad/codex/testtime1/s3/report.md>)

---

## The report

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
