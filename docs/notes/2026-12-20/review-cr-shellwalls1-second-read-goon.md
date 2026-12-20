# Review CR, second read of shellwalls1: go-on after a probe that did not end (to the same reviewer), 2026-12-20 (decisions N-620, N-611, N-597)

Your second read started at 04:54. At 05:00 you started your probe on
`main`'s worktree (`PROBE_MODE=main`, `review_cr_r2`) **as a background
task**, and your turn has waited on it since ("root agent idle; waiting
for 1 background task(s) to finish"). The probe wrote its last row at
05:44 (`probe_r2_main.tsv`, 2,100 lines, the last three
`nested_draft  s10_c2.5_t1_12_t2_5_open2_bot_top`) and then ran one
core at 100% for 1 h 45 min without another row: 231 minutes of CPU in
all. I stopped the run at 07:28. Nothing of the read is lost but the
time: your table is where you left it, the trial's side
(`probe_r2_trial.tsv`) was never started, and no report was written.

## What the probe was doing

By your own loop the next case is
**`nested_draft  s10_c2.5_t1_12_t2_5.8_open1_bot`**: the drafted tube
at scale 10 (800 x 600 x 400, draft from `c = 25`, first wall 120),
then the inner Shell with a wall of 58, one opening, on its first
route. On `main` (`1f8cf908`) that build did not end in 105 minutes of
one core. **That is a result, not an accident, and it goes in your
report as a row:** "did not end; stopped by the architect after 105
minutes of CPU". Whether the trial does the same is the question this
branch owes an answer to.

## How, from here (not optional)

1. **Every command in the foreground, waited for in the same turn. No
   background task at all.** This is the rule you were given and the
   one that cost the morning. If a command may run long, it still runs
   in the foreground, with a bound on its CPU time (next point).
2. **Every run of your probe is inside a CPU limit**, in a subshell:
   `( ulimit -t 900; PROBE_MODE=trial CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid-model --test review_cr_r2 -- --nocapture )`
   The system ends a process that has used 900 seconds of CPU; nothing
   is killed by hand and no `timeout` is used. Build the probe first
   (`--no-run`) so that the limit is the probe's and not the
   compiler's.
3. **The probe says what it is about to build before it builds it**:
   one line per case and route, written and flushed, so that the last
   line of the table names a case that did not end. And it can be told
   which cases to run and which to leave out (an environment variable
   with a group's name, a case's name, a list to skip).
4. First remove what the stopped run left:
   `crates/model/tests/review_cr_r2.rs` is still in `reviewRm`
   (`git status --short` must be empty in both worktrees before you
   go on and when you end).
5. Keep `progress.md` current after every step.
6. The other rules of your message stand, all of them: four threads;
   the app only hidden, ended with the remote client's `quit`, never
   `kill` or `pkill`, never a window script under `timeout`; `solid
   --help`, `solid` alone or an unknown flag opens a real window on
   the owner's screen; never Open, Import STEP, Save As, Export STL or
   Export STEP; read only under your two worktrees and your folder; if
   a command is refused by your permission mode, do not end the turn
   on it.

## What to do

1. **The case that did not end, alone, on the trial first and then on
   `main`,** each inside the CPU limit, each of its three routes
   (`mesh_only`, `for_command`, `new`) as a run of its own if your
   probe can do that: ended in how many seconds of CPU with what
   answer, or did not end in 900. Then its neighbours, to say where it
   begins: the same tube at scales 0.1 and 1; the inner wall at 5 and
   at 6 (half the first wall); two openings; the tube with `c_ratio`
   1.2. One table: case, route, `main`, trial.
   - If the trial ends and `main` does not: say what the trial
     answers and whether that answer is right against your hand
     figure.
   - If neither ends: it is `main`'s own and is listed apart, with
     what a person would do to meet it (a Shell of a shelled drafted
     block, the second wall just under half the first). Say whether a
     smaller part does it too.
   - If the trial does not end and `main` does: that is a finding.
2. **The rest of your probe on the trial**, with that case and any
   other that hits the limit left out and listed: the groups your
   table on `main` does not have yet (`nested_box`, `nested_cup`,
   `item4_chev`, the changelog's examples) and the ones it has.
3. **The rest on `main`** for the groups it lacks, the same way.
4. **Then the read as your message asked it**, items 1 to 6, the runs
   on `reviewR` in its "Runs" section, and `report2.md`. What you had
   already settled before 05:00 stands; do not repeat it.

Aim to hand back within two hours. If the time runs out, write
`report2.md` with what you have and list what is left: a report with
gaps named is worth more than a turn that ends without one.

## Hand back

As your message says (`report2.md` in your folder and as your last
message; first line `Clean` or `Not clean — …`), with one section
added before the rest: **the case that did not end**, its table, and
which of the three outcomes above it is.
