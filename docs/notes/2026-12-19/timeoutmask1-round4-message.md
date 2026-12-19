# timeoutmask1, round 4: four tests whose verdict depends on the machine (message to the agy engineer), 2026-12-19 (decision N-553)

Run every command in the foreground and wait for it in the same turn;
no background tasks. If a command is refused by your permission mode,
do not end the turn on it: say what was refused and go on with what
you can.

Your branch was read clean twice and its facade run on the second
machine was green. Its whole run there was red on one test of yours,
and that test is the reason it does not merge today. The node's note:
`docs/notes/2026-12-19/node-whole-timeoutmask1-d948b046.md` (on
`main`; a copy is in your folder as `node-whole.md`).

    test fresh_torus_returning_late_keeps_exact_body_and_single_pass_cpu ... FAILED
    panicked at crates/engine/tests/timeoutmask.rs:96:5:
    expected fresh torus to keep its exact body when finishing past its allowance
    (exact_base=43.37ms, base=ExactCost { ..., cpu: 64.213ms })

Everything else was green there: 5,493 passed, the kernel's 2,589
among them, 39 volumes, 34 demos. On this machine the same test
passed 250 times under load.

## What is wrong, as I read it

The test measures a CPU time, takes eleven allowances as fractions of
it, and asserts that in at least one of them the build ended exact
and more than 5 % past its allowance. Whether such a step exists
depends on how the first, cold build compares with the warm ones and
on where the last poll falls, on that machine. On the node there was
none. The law (T(a): a build that finishes after its last poll and
past its allowance keeps its finished body) may hold there perfectly;
the test cannot tell, and a test that cannot tell is red or green by
the machine. N-078 lets speed be measured in CPU time. It does not
let a verdict hang on two CPU times happening to straddle each other.

Four tests have this shape:
`crates/engine/tests/timeoutmask.rs` lines 76 to 99 (the torus), 121
to 142 (the Chamfer's refusal), 163 to 181 (the named refusal), and
the module test in `crates/engine/src/mesh_engine.rs` lines 1352 to
1420 (`saw_late_truth`). Three of them passed on the node this time.

## Ruled (N-553)

**Lateness is placed by count, not found by scanning times.** The
budget (`BuildBudget`, `mesh_engine.rs:74`) gets a second maker that
only tests can reach: it expires at its N-th poll. A module test asks
a whole build how many polls it makes, P, and then builds once for
every N from 0 to P + 1. For every N the answer is the timeout or the
finished truth, never anything else; **at N = P + 1 and at the N that
falls after the last poll it is the finished truth**, the body or the
refusal's own words, and that is "late" by construction. The same for
the Chamfer's refusal, the named refusal and the torus.

- The four scans go. What an integration test can still say without a
  coincidence stays: at any allowance the answer is the timeout or the
  truth; the kept torus at a zero allowance costs no kernel work
  (counts, as it does now).
- If the number of polls of one build is not the same from run to
  run, say so with the counts of 20 runs before changing anything, and
  stop: then the seam has to sit elsewhere and I rule again.
- No sleep, no wall clock, no shorter deadline, no assertion on a
  ratio of two measured times.

## First: take `main` in

`git merge main` in your worktree (`.worktrees/new/reviewP`). If the
merge touches a file under `crates/engine/src` or `vendor/`, say which
and how you resolved it. Today it should bring notes and decisions
only.

## Done means

1. Each of the reviewer's take-outs red on the count-placed tests,
   alone, and restored: T(a) out of `exact_until`; T(a) out of
   `build_named` (`resolve_timed_out`); the refusal's own words masked
   by the timeout. Panic lines.
2. Each new test 40 times in a row with four other cargo runs loading
   the machine, and 40 times alone: every one green; the count of
   polls printed and equal across runs.
3. Runs (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release,
   offline, one at a time): the engine's whole crate; the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`),
   because you change a file under `crates/engine/tests`; the facade's
   crate only if you touch `vendor/` (you should not need to).
4. Nothing but tests and the test-only maker changes. If a law's code
   has to change for the count-placed test to pass, stop and say why:
   that would be a finding on the law, not on the test.

## Rules

As in round 3. The app is not needed for this round: do not start it.
`patch` in this shell fetches from the network: `git apply` or
`/usr/bin/patch`. Commit on `timeoutmask1`; nothing is pushed.

## Hand back

`report4.md` in your folder and your last message the same text:
start and end from `date`; the merge; the maker and where it lives;
the four tests before and after; P for each build; the take-outs; the
80 runs of each; the runs with exit, passed, failed, ignored, seconds;
`git log --oneline cfb47caf..HEAD`; `git status --short`; every probe
not run.
