# Review AU of `testtime1` at `c2ba64c4` (Opus, fresh): clean, 2026-12-13

The reviewer's report, word for word, as it reached the architect at 02:42. Its brief:
`../2026-12-12/review-au-testtime1-brief.md`. What followed: decision N-273. Its logs, raw
records and scripts are in the session folder `scratchpad/reviewAU/` (cleared by a reboot);
its two scripts are copied beside this file in `review-au-evidence/`.

---

**Clean**

Review AU of `testtime1` at `c2ba64c4`, 2026-12-12 22:43 to 2026-12-13 02:40 (times from `date`). The answer to the review's question: yes, the cheaper tests are the same tests. No test is dropped or weakened. No fault I put back is caught by polling and missed by notices. No wait hangs or passes wrongly. The shipped program differs from `a8d0d7cd` only in the line numbers inside its panic messages. The findings below don't block the merge, but four of them correct the record.

## Findings, worst first

1. **"All 6,968 settled observations match byte for byte" held for the engineer's pair of runs, not for a third run.** My notice run of the three modules (70 passed) gives 6,968 settled observations and the digest `1c0182e0…7916`, not `8d8986d9…5d40`. `orders` and `meanings` match exactly (`9ad3bc01…`, `f52b6d49…`). `health_table` differs in exactly one record: the starting settlement of `the_cost_of_one_edit_of_a_thirty_row_part`.
   - In both of the engineer's runs (polling and notices), Hole 29's exact build ran out of CPU time: "Exact geometry timed out. Choose Rebuild…", with the row reading `Hole 29 (failed: out of CPU time)`.
   - In my run it gave the real reason: "The hole axis no longer meets the body", with the row reading `Hole 29 (failed)`.
   - So the digest includes a state that depends on the machine's load. Matching digests are a necessary check, not proof of sameness. Even a harness that saw no passing states at all would match them. The proof is item 4.
   - I recomputed the engineer's own digests from its raw records with my own script, and they reproduce exactly.
   - Unrelated to the branch: the test's settled words depend on a CPU allowance. It passes either way, because it asserts only `starts_with(words) && contains("Hole 29")`.
2. **The condition N-206(b) set has not been shown by the engineer:** "every rule-out switch still fails the cells it failed, shown by runs". Its three hand-backs say the fault switches were not run.
   - I ran four of them both ways. They fail identically, cell by cell and in the same fault counts (item 4).
   - `STATUS1_OUT_OWN_COUNT`, `_SHORT_HEALTH`, `_HOLD` and the two rule-outs of the notices oracle (N-201) are still unrun by anyone on this branch.
3. **No one has run the app's whole crate on any head that has the wait in.** The engineer's whole crate was at stage 1 (`cae3aa1e`, before the wait). Stage 2 has only the three modules plus "fourteen default checks".
   - The change also rewrites `tests::wait_for_file` (137 call sites, all outside the status modules) and `refresh::tests::round` (used by other refresh modules).
   - I ran the harness's own tests plus `shown_parts` and `drafts`: 45 passed.
   - The rest waits for the release check on the merged tree, per N-206(c). It is the open risk of a missed wake.
4. **A recorded fault no cell holds, either way (the table's gap, older than this branch).** I put back refreshflake's guard (`524a220f`: a nested answer taken after the part's history; `replies.rs`, the `continue` beside "The part's history came first…"). The whole `orders` module still passes 16 of 16 by notices and 16 of 16 by polling, and 7 of 7 in a narrower set each way. No cell of `orders` feels it. That is a hole in the table, not a loss caused by notices.
5. **The record.**
   - N-260 is cited by this review's brief and by hand-back 3, but it is not in `docs/DECISIONS.md`, neither in the working tree nor in `main`'s.
   - The branch adds no changelog line for the piece, although follow-up 2 said "your piece stays under ## v0.34.4".
   - Nothing builds `--features testtime`, so it can rot. It also needs `RUSTC_BOOTSTRAP` and the unstable `thread_spawn_hook` on macOS; a build without them fails on stable.
6. **Smaller observations.**
   - Taking out the per-history-part notice (`part_ready` in `combine.rs`) changes no test's result; the batch's final wake covers for it. No test holds it.
   - Seven `set_ui_signal` sites remain unconverted: `sketch_ui.rs:128`, `dimension_edit.rs:184`, `replacement.rs:177` (hole fields), `export.rs:100`, `deferred_input.rs:209`, and the viewport's `scene_reply` and overlay workers. None of them feeds a condition that a new wait waits on. A future wait that needs one would sit for 900 s, then fail with its name.

## Item 1: what is compiled into the shipped program

The `testtime` feature is declared in each crate and enabled by nothing in the workspace. It is off in `cargo build --release -p solid` and in the plain `cargo test`.

**Binary check.** I built the shipped program from `a8d0d7cd` and from `c2ba64c4` at the same path. Both are 101,619,064 bytes. They differ in 6,967 bytes:
- 6,831 in headers and link-edit data;
- 113 in `__DATA_CONST,__const` and 16 in `__bss`;
- 7 in `__TEXT,__text`: `movz` immediates of panic-location line numbers (for example 98 to 116).

`strings` finds no `worker_notice` and no `testtime` in the head's program.

| File | What reaches the shipped program |
|---|---|
| `answer_gate.rs` | nothing (module is `#[cfg(test)]`) |
| `combine.rs`, `file_commands.rs`, `replacement.rs`, `replies.rs` (the `display_worker` and `build_worker` wakes) | `#[cfg(not(test))]` gives the same `SignalToUI::set_ui_signal` as before; notifier, hooks and records are `cfg(test)` or `testtime` |
| `main.rs`, `refresh.rs` | nothing (`cfg(all(test, testtime))`) |
| `display_worker.rs`, `lib.rs`, `solver.rs`, `model/file.rs` | nothing (`testtime` only) |
| `mesh_engine.rs` | `let expired = deadline.expired(); if expired` replaces `if deadline.expired()`, evaluated at the same point: same behaviour |

No order, lock or message changes, and no cost is added on the UI thread. With the feature on, the same 45 harness, `shown_parts` and `drafts` tests pass.

## Item 2: the wait

- **No missed wake is possible.** The mailbox is one `mpsc` channel per test thread, and it keeps its own sender, so a wait never returns because the channel is disconnected. Every worker publishes its reply and then wakes: display worker, task worker, `spawn_reply` and the history parts all do so. A notice sent between the poll and the wait stays queued.
- **A wait can return on any notice, including a stale one.** Every caller then re-checks its own condition in a loop: `quiet`, `gate_has_all`, `gate_waiting`, `s.file` or `history.receive`. No assertion follows a wait without that re-check.
- **Deadlines.** Every wait is bounded by its loop's `GATE_WAIT`, which is `tools/gate/hang-seconds` (900). Each panics with "timed out waiting for {what}".
- **No sleep, no spin, no shorter deadline and no assertion on elapsed time** in the change (checked with grep). The engine's existing 5 ms sleep in `exact_until` was there before the branch.
- **A worker that ends without an answer still wakes the test.** A panic does: `supervise` pushes the failure and wakes, as does `DisplayWorker::on_exit`. A cancelled or replaced job leaves only stale notices behind, and the new job then wakes.
- **Probes:**
  - Display worker's exact-stage notice dropped: the test failed at 900.06 s, naming "display, nested build or history answer in round […]", and used 0.49 CPU s. No hang, no pass.
  - Every notice sent twice: 7 of 7 `orders` tests pass.
  - History-part notice dropped: 3 of 3 pass (finding 6).
  - Eight `orders` tests, including E, twenty times by notices: 160 passed, 0 failed.

## Item 3: no test dropped or weakened

`cargo test --release --offline -p solid -- --list` lists 1,183 names at `a8d0d7cd` and 1,183 at the head, identical. The main binary has 1,174, the same list with `testtime` on.

The branch removes only `std::thread::yield_now();` (eight sites) from test files, plus the reshaped `recv_timeout(...).expect("waiting for the failed history")`. No `#[test]`, assertion or `ignore` is touched.

What a test sees now:
- The oracle is still applied only on takes that change the window (`notices::take` checks only when TAKES moved), so the unchanged polls that are gone were never judged.
- Gated orders are fixed by the test's own releases, not by timing.
- Ungated rounds now take right after each reply, or immediately after a take that changed something. Before, they took whenever the spinning thread got a core. The batching of replies into takes depends on timing both ways.
- No assertion was asserting "at every take" on takes that are now skipped.

## Item 4: faults put back (both ways from one binary; the only difference is `AU_POLL=1`, which restores the old spin exactly)

| Fault, from the record | Cell | Notices | Polling |
|---|---|---|---|
| a count that included a row it should not (`STATUS1_OUT_CLASS`, review AI) | `…long_build_is_pending_point` | failed: "unexpected notice for Hole 1 (4 of 4 cut)" | failed, same message |
| status names the wrong rows / skips a part (`STATUS1_OUT_EVERY_PART`) | `the_reviewers_findings_in_every_order` | 22 faults, finding 1 | 22, finding 1 |
| a false "every other feature is built" (`STATUS1_OUT_TRUE_CLAIM`) | same | 33, finding 2 | 33, finding 2 |
| no status composed after an edit (`STATUS1_OUT_EDIT_COMPOSE`, review AD finding 3) | same | 11 + 11 + 11 | 11 + 11 + 11 |
| answer taken out of turn (refreshflake guard) | `orders` whole | **16 passed** | **16 passed** (finding 4) |

Every failure was on content; none came from a wait running out.

**One step to the side, a passing-state fault.** I planted a count of waiting rows one too many, applied only while a row reads "(checking)". It cannot appear at settlement. It sits on exactly the states that the engineer's data show polling sees more often (below).
- Test E, four runs each way: every run gave "8 faults in 14 orders", with the same seven orders (`Cut(1)` and all six `InTurn`).
- So the passing states that the tables judge are still judged.

## Item 5: the study of states

From `post/pairs.tsv`, "none systematic" is true only under its all-runs-against-none rule. That rule has little power: a state seen 80 per cent of the time one way and never the other is flagged only about a third of the time.
- A looser count (seen in at least 3 more runs of 5 on one side): E has 3 states leaning to polling and 20 leaning to notices; D and F have none.
- The polling-leaning states are E's counts with "(checking)" rows at intervals 18 and 60, seen in 4 or 5 polling runs against 1 or 2 notice runs. Example: "Ready" with `Fillet 1 (checking)`, 5 of 5 against 2 of 5.
- The method could not prove that no state is lost. Item 4's planted fault, sitting on those very states, is the stronger evidence.

## Item 6: the figures

**Three modules by notices, with counters, at the head:**
- 70 passed; real 4,825.45, user 13,371.08, sys 133.38 seconds.
- CPU 13,504 s, against the engineer's 13,200.
- Settled-observation digest: see finding 1.
- The engineer's analyser on my data: 346,094 repeats, 11,494 CPU s, vary 0.

**`meanings` alone, polling against notices (counters on, same binary):**

| | Tests | CPU s | Real s | Engineer's figure |
|---|---|---|---|---|
| Polling | 14 passed | 760.5 (attributed 760.2) | 201.46 | 823.6 attributed |
| Notices | 14 passed | 307.0 | 201.79 | 296.2 attributed |

The engineer's figures were attributed within a run of all three modules.

## Item 7: table 3

- **What makes two requests "the same":** a SHA-256 of the document's JSON at submission, the rollback, the body id, and a digest of the flags, the allowance, `{solid:?}` and imported STEP text.
- **Is a repeat's answer compared with the first's?** Yes: geometry, names, bounds and volume (`vary`, 0 in theirs and mine). But a repeat is counted only when its answer matches, so the figure is circular in that sense. Timeouts and cancellations are left out entirely, and they are exactly where answers vary: the Hole 29 case gave "timeout" in theirs and the real error in mine.
- **Reasons a remembered answer could differ from a built one, or change what a take sees:**
  - the CPU allowance used up across attempts within `build_named`;
  - `retired_wait` after a timeout;
  - the engine's own caches (`kept` is process-wide and Weak, so it hits only while the window holds the body; `meshes` is per engine);
  - `extrusion_next_faces` filled lazily on a shared `Arc<Mesh>`;
  - pick-resolution hints from the previous mesh;
  - and the side effects of a build that are themselves table states: the first-allowance notice (`still_building`), retries and the "(checking)" interval that the N-139/N-159 long-build cells judge.

## Runs (four threads; one heavy run at a time)

| Run | Result | real / user / sys s |
|---|---|---|
| testtime build | ok | 56 / 163 / 3 |
| three modules, notices | 70 passed | 4,825 / 13,371 / 133 |
| base copy build + list | 1,183 names | 249 / 890 / 21 |
| head list build | 1,183 names | 40 / 121 / 5 |
| harness + `shown_parts` + `drafts` | 45 passed | 81 / 196 / 4 |
| same, testtime on | 45 passed | 70 / 193 / 4 |
| CLASS, notices / polling | failed / failed | 1.3 / 0.1 / 0.0 and 0.1 / 0.1 / 0.0 |
| point cell clean, polling | 1 passed | 26 / 28 / 6 |
| TRUE_CLAIM, notices / polling | failed / failed | 168 / 154 / 1 and 159 / 269 / 7 |
| EVERY_PART, notices / polling | failed / failed | 145 / 123 / 1 and 194 / 334 / 8 |
| EDIT_COMPOSE, notices / polling | failed / failed | 187 / 172 / 1 and 187 / 330 / 5 |
| planted passing fault on E, 4 + 4 | 8 failed, same faults | first pair 40 / 47 / 0 and 39 / 84 / 1 |
| out-of-turn, 7 `orders` tests | 7 passed each way | 114 / 301 / 2 and 111 / 603 / 37 |
| out-of-turn, `orders` whole | 16 passed each way | 608 / 1,753 / 10 and 654 / 3,884 / 101 |
| exact-stage notice dropped | named timeout | 900 / 0.5 / 0.0 |
| notices sent twice | 7 passed | 112 / 303 / 2 |
| history-part notice dropped | 3 passed | 125 / 279 / 2 |
| eight `orders` tests ×20 | 160 passed | sum 4,046 / 7,955 / 65 |
| `meanings`, polling / notices | 14 passed each | 201 / 723 / 38 and 202 / 303 / 4 |
| shipped-program builds | ok | base 24 / 63 / 2; head at same path 18 / 43 / 2 |
| engine tests | 26 passed (`display_worker`, `mesh_engine`, `retry_tests`, `worker::`, `sketch::solver`) | 19 / 43 / 1 |
| model tests | 72 passed (names containing `file`) | 276 / 309 / 22 |

Builds in the copies used a private target folder: `reviewAU/target`.

**One mistake of mine, reported as such.** My first try at the harness run used the bare filter `tests::`, which matches the whole crate. I stopped it after about 180 s with TaskStop and confirmed my process had gone. It counts as no run. (A process left running at that check was another worker's binary under `.worktrees/v016`; I did not touch it.)

## Probes not run

- `STATUS1_OUT_OWN_COUNT`, `_SHORT_HEALTH`, `_HOLD` and N-201's two rule-outs, either way.
- The app's whole crate and the 1,060 tests outside the three modules (the brief excluded them; finding 3).
- The demos and the volumes.
- A polling run of the whole three modules (the brief excluded it).
- A second notice run of the whole three modules, to see how often the Hole 29 timeout happens.
- A notice dropped from `wait_for_file`'s file worker, from the task worker's batch end, or from a panicking worker.
- A replaced document or a cancelled build under a wait.
- The tests with one test thread, and alone in any order.
- A cell that holds the refreshflake guard, found and run.
- `--features testtime` without `RUSTC_BOOTSTRAP`.
- The window (not needed; never started).

## State left

- Worktree `/Users/edwardtan/git/solid-new/.worktrees/v019`: `git status --short` empty, HEAD `c2ba64c4`; only its `target/` was built into.
- Nothing of mine is running (checked with pgrep), nothing was committed, and nothing under `docs/notes/` was touched.
- Everything is in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewAU/`:
  - logs in `logs/`, raw counter records in `nall/`, `mpoll/` and `mnotice/`;
  - the switch copy in `au/`, its changes in `scripts/switches.diff` (the planted passing fault is in `au/app/src/replies.rs`, not in that diff);
  - the digest script `scripts/digest.py`;
  - `base-a8/` holds `a8d0d7cd`, and `base/` now holds the head, rebuilt at the same path for the binary comparison.
