# Review AU: the branch `testtime1` (the tests' cost, stage 2), read by an engineer who wrote none of it

From the architect, 2026-12-12. You are a reviewer on a 3D CAD application in Rust (the
project is at /Users/edwardtan/git/solid-new). The branch was written by an engineer of
another kind than you (a Codex agent); you start without its context, and that is the
point. You change nothing in the repository: findings only.

## What the branch is

The app's test crate costs about ten core-hours a run, 86 per cent of it in three modules
of status tables (`app/src/refresh/tests/health_table*`, `orders.rs`, `meanings*`), and
more than a third of the whole was the test harness spinning while it waited for the
workers (decisions N-206, N-236). `testtime1` is the piece that answers it:
- **stage 1**, the measurement: counters behind a cargo feature `testtime`
  (`crates/engine/src/testtime.rs` and small hooks in the engine, the model and the app);
- **stage 2**, one thing alone: **the harness waits for the workers' notices in place of
  polling** (`app/src/tests.rs`, `app/src/tests/worker_notice.rs`, and what they need in
  `app/src/replies.rs`, `answer_gate.rs`, `refresh.rs`, `crates/engine/src/display_worker.rs`,
  `mesh_engine.rs`).

The engineer's word for stage 2 on the head `c2ba64c4` (which has `main` at `a8d0d7cd`
merged): the three modules whole pass 70 tests each way; all 6,968 settled observations
match byte for byte between polling and notices (one SHA-256 over them); CPU falls from
32,987 to 13,200 seconds; no state is systematically seen by one method and not the other;
all 1,154 earlier test names remain, with 20 of `main`'s since (1,174).

**The question of this review: are the cheaper tests the same tests?** Clean means: no
test dropped or weakened, no fault that the status tables caught by polling that they miss
by notices, no wait that can hang or pass wrongly, and nothing in the shipped program
changed in behaviour.

## Read first

1. /Users/edwardtan/git/solid-new/AGENTS.md: the rules, what a reviewer does, and
   "Checking the running app" (a test waits for something it can observe, up to the number
   of seconds in `tools/gate/hang-seconds`, and names what it was waiting for; it never
   depends on the clock; speed is measured in CPU time or in counts: decision N-078).
2. In /Users/edwardtan/git/solid-new/docs/DECISIONS.md: N-078, N-206, N-221, N-236, N-260.
   **Each ruling is the architect's and may be wrong: say so as a finding where one is.**
3. In /Users/edwardtan/git/solid-new/docs/notes/2026-12-12/ : `testtime1-brief.md`,
   `testtime1-codex-followup-1.txt` and `-2.txt` (what was asked), the three hand-backs
   `testtime1-handback-codex-1.md`, `-2.md`, `-3.md` (the engineer's word: every claim is
   to be checked, none believed), and the tables `testtime1-stage1-table.md`,
   `testtime1-stage2-table.md`, `testtime1-stage2-table3.md`, `testtime1-stage2-states3.md`.
4. /Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md: **the rules that are not
   negotiable. They bind you as written, with three changes for a reviewer:** you commit
   nothing; "your worktree" and "your report folder" are the two named below; where it says
   the whole runs are made once on the final head, yours are listed below.

## Where you work

- **Your worktree: /Users/edwardtan/git/solid-new/.worktrees/v019 , detached at
  `c2ba64c4`.** Its `target/` is warm: no `cargo clean`. `git diff a8d0d7cd c2ba64c4` is
  the branch's own change (23 files, 752 lines added, 15 removed). You may add probes and
  take changes out there, one at a time and never while a run of yours builds from it;
  **before you end it is as you found it (`git status --short` empty, HEAD `c2ba64c4`),
  and you commit nothing.** For a comparison with polling use a private copy with the wait
  reversed (`git archive HEAD | tar -x -C <copy>` in your folder, with a target folder of
  its own), as the engineer did.
- **Your report folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAU/**.
- The engineer's logs, raw observations and scripts:
  /private/tmp/claude-501/s/283008210176/scratchpad/codex/testtime1/ (read only; `post/`
  holds the settled records of both whole runs).
- Your share of the machine is four threads: `export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`
  before every cargo command. Four other workers are running. A long run is waited for.
- You do not need to start the app's window for this review. If you do: only hidden, with a
  file path and private folders, stopped only with the remote client's `quit` (the rules
  file gives the line); the binary has no `--help` (`solid --help` or a bare `solid` opens
  a real window on the owner's screen); never `kill` or `pkill`; never touch a `solid`
  process you did not start.

## What to do, in this order

1. **What reaches the shipped program.** Eleven files that are not tests changed
   (`app/src/answer_gate.rs`, `combine.rs`, `file_commands.rs`, `main.rs`, `refresh.rs`,
   `replacement.rs`, `replies.rs`; `crates/engine/src/display_worker.rs`, `lib.rs`,
   `mesh_engine.rs`, `sketch/solver.rs`; `crates/model/src/file.rs`). For each changed
   line: is it compiled only under `cfg(test)` or the `testtime` feature, and is that
   feature off in `cargo build --release --offline -p solid` and in the plain
   `cargo test --release --offline`? What is compiled into the shipped program: does it
   change an order, a lock, a message or a cost on the UI thread (rule 4: the UI thread
   never blocks)? Is there a test that the feature builds (so it cannot rot), and does the
   default test run behave the same with the feature on?
2. **The wait itself.** Read `app/src/tests.rs` and `tests/worker_notice.rs`. Can a notice
   be missed (sent after the state was read and before the wait began)? Can a wait return
   on a notice that is not the one it names, and then assert on a state not yet settled?
   Does every wait end at `tools/gate/hang-seconds` and name what it waited for? Is there a
   sleep, a spin, a shorter deadline or an assertion on elapsed time anywhere in the change
   (`grep`)? What wakes a wait when a worker ends without an answer (a panic in a worker, a
   cancelled build, a replaced document)? Probes: drop one notice by hand (does the test
   fail naming its wait, or hang, or pass?); send one twice; run a narrow, concurrency-heavy
   set (the `orders` module) twenty times and count failures.
3. **No test dropped or weakened.** List the test names of the app's crate at `a8d0d7cd`
   and at the head (`cargo test --release --offline -p solid -- --list`): none gone. In the
   diff of the test files: is any assertion removed, loosened or moved behind a condition?
   Does any test now observe fewer takes than it asserted on before (a cell that asserted
   "at every take" and is now shown only the takes a notice wakes it for)? Say exactly
   what a test sees now that it saw before, and what it no longer sees.
4. **The known faults, put back.** This is the heart. Find in `docs/DECISIONS.md` and the
   git history four faults that the status tables were written to catch or did catch (a
   status that named the wrong row, a notice said while a row was still waiting, an answer
   taken out of turn, a count that included a row it should not: choose them from the
   record, and say which), put each back in a private copy, and run the cells that hold it
   **by notices and by polling**: each must fail both ways, on content and not on a wait
   running out. A fault that polling catches and notices miss is the finding this review
   exists for. Then one step to the side: a fault that shows only in a passing state (a
   wrong status for one take between two answers): is there any cell that held such a
   thing by polling, and does it still?
5. **The engineer's study of states** (`testtime1-stage2-states3.md`, `one-sided3.md` in
   its folder): 32 pairs seen only by polling and 108 only by notices over five runs each
   way. Is "none systematic" supported by its data, and is its method able to find a
   systematic difference if there were one?
6. **The figures.** Run the three status modules whole on the head, once, by notices
   (about an hour and a half at four threads: wait for it), with the `testtime` counters if
   the engineer's runner needs them: 70 passed? the same SHA-256
   (`8d8986d91b28f9667e80cf54da5f430beaa4ca8d8f9182b9f9d50ff748ab5d40`) over the settled
   observations? CPU seconds near 13,200? Then `meanings` alone by polling in your private
   copy against the engineer's figure for it. Do not repeat the whole polling run.
7. **Table 3's reading** (`testtime1-stage2-table3.md`): of 374,769 exact builds asked for
   by these modules, 346,584 repeat one already made in the same process, 11,192 CPU
   seconds of the 13,200. The architect's ruling on remembering them in tests is in N-260,
   with its conditions. You are not asked to build anything: say whether the table's
   counting supports the figure (what makes two requests "the same"? is the answer of a
   repeat ever compared with the first's?), and name any reason in the code why a
   remembered answer could differ from a built one.

## Runs

Item 6's; item 2's twenty; item 4's cells; the app's `tests::` module (the harness's own
tests) and `refresh::tests::shown_parts`, `drafts`; the engine's and the model's tests that
the changed files reach. Not the app's whole crate, not the demos, not the volumes: once, on
the tree that holds this version's branches.

## Hand back

Your final message is your report (you cannot write it as a file with the Write tool; keep
logs and probes in your folder through the shell). First line: **Clean** or **Not clean**.
Then: the findings, worst first, with steps and what was seen and expected; item 1's answer
in a short table (file, what is compiled into the shipped program); item 2's answers and
probes; item 3's list; item 4's four faults with the verdict each way; items 5 to 7 in a few
lines each; the runs with counts and real/user/sys seconds; **every probe you did not
run**; the state you left the worktree in.
