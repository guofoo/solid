# `refreshflake`: the cause of three tests that failed once each on a busy machine

To a fresh engineer. You are an engineer on "Solid", a SolidWorks-class 3D CAD application
in Rust on the Makepad framework. This is a diagnosis first and a repair second. You wrote
none of the code around it.

Read first, whole: /Users/edwardtan/git/solid-new/AGENTS.md ("Checking the running app"
binds you: a test waits for something it can observe and never depends on the clock; a
check that a body is exact uses the display worker's final answer), and decisions N-078,
N-116 and N-125 in /Users/edwardtan/git/solid-new/docs/DECISIONS.md .

## What was seen

Three tests of one module, `app/src/refresh/tests.rs`, have each failed once, each on a
different tree, each time while the machine was busy with other builds; alone, and in
the release check of 2026-12-06 (which runs alone), all of them pass:

- `rolled_back_the_chamfer_alone_reads_failed`: its line `assert!(status.contains("Chamfer 1"))`
  (review AA's run of the app's crate, 2026-12-05, 928 passed 1 failed);
- `a_first_solid_that_cannot_build_is_the_one_failure_and_what_stands_on_it_waits` (once,
  in a loop of the architect's on another build, with the machine overloaded);
- a third of the same module, on an earlier tree (not recorded which; the history of the
  notes under `docs/notes/2026-12-05/` names it if you need it: grep for `refresh::tests`).

Each drives the real app state without a window (`opened(BRACKET)`), changes a size so
that a feature fails, and samples the status and the tree with the helper `round()` until
the round is "quiet": no root or nested build pending, no row "(checking)", and every
failing root has its history.

## The question that matters (decision N-125: a red test is weighed by what it could hide)

Which of these is it?

1. **The test stops looking too early.** `round()` calls the round quiet while an answer
   that will change the status is still on its way (for one: the display worker's first
   answer is approximate because its allowance of CPU ran out on a slow core, nothing is
   then "pending" by `round()`'s test, and the failure comes with the final answer). Then
   the repair is in the helper: it waits for the thing it can observe that says the last
   answer has come.
2. **The window would say the wrong thing.** On a slow machine a person changes the
   Chamfer to 15 mm and the status never names "Chamfer 1", or names it and then loses
   it, or a row never reads "(failed)": an answer that comes late is dropped, or is
   overwritten by an older one, or the receipt rule of N-116 loses the notice. Then it is
   a fault of the program, of the kind that holds a release (a feature fails and the
   person is not told), and the repair is there, held by a test that fails with it out.

A hypothesis from reading, not to be taken as the answer: the first of the two. Show which
it is by running, not by reading.

## How to make it happen without loading the machine

Do **not** start many test processes at once to imitate a busy machine (the architect did
that on 2026-12-05 and drove the load above 300: nothing was learned). Run **one** test
process, forced onto the efficiency cores at background priority:

    /usr/sbin/taskpolicy -b <the app's test binary> refresh::tests::<name> --exact --nocapture

(the test binary is under `target/release/build/solid/<hash>/out/solid-<hash>` in your
worktree after `CARGO_BUILD_JOBS=6 cargo test --release --offline -p solid --no-run`;
find it with `find`). Run each of the module's tests so, fifty times each, one process at
a time, and count. If that does not fail, say so and try what else slows one process
without loading the machine (a smaller first allowance set through whatever the tests
already use to set it; never a sleep in product code). Then, with a log line where each
answer is taken (`App::take_built` in `app/src/replies.rs`, `State::install_history` in
`app/src/history.rs`, `publish_build_notices`) and a print of `round()`'s samples, show
the order of events in a failing run beside a passing one.

## Rulings

- **A.** The cause is shown by a failing run's own log before anything is changed. If it
  cannot be made to fail, hand back with what was tried and the counts: nothing is
  changed on a guess.
- **B.** If it is the test (1): `round()` waits for what says the last answer has come, as
  a thing it can observe; no sleep, no longer deadline, no retry of the assertion. Every
  other helper in the app's tests that decides "the round is over" in the same way is
  listed and repaired with it (grep for `root_builds.pending` and `GATE_WAIT` in
  `app/src`), and the tests of the model's crate that take a first answer where they mean
  the final one are listed, not changed (they are another piece: `finalexact`).
- **C.** If it is the program (2): stop and tell me (SendMessage to "main") with the log
  before repairing, because the repair then meets the receipt rule of N-116.
- **D.** Done means: with the repair out, the forced-slow run fails at a rate you state
  (n of 50 per test); with it in, 0 of 50 per test for every test of the module.

## Setup and rules that are not negotiable

- Your worktree and branch are named in the message that gave you this brief. You commit
  on that branch only. Nothing is pushed. History is never rewritten.
- Offline builds with `CARGO_BUILD_JOBS=6`. The machine is shared with four other
  workers: one heavy run at a time, **in the foreground of your own turn: never leave a
  run in the background and end your turn.**
- To apply or reverse a diff use `git apply` / `git apply -R`. **Never type `patch`** (in
  this shell it is an alias that fetches a package from the network), and never `log`,
  `ni`, `ns`, `nrb`, `nrd`, `myip`. No network requests, no installs, no new crates.
  `../mp/makepad`, `../mp/relax` and `../solid` are read-only.
- You do not need to start the app by hand for this. If you do: only `MAKEPAD_HIDE_WINDOWS=1
  SOLID_DATA_DIR=<yours> SOLID_LOCK_DIR=<yours> <binary> --remote <a copy of a file>`,
  stopped with `solid-remote N quit`. **The binary has no `--help`: `solid --help`, a
  bare `solid` or any unknown flag opens a real window on the owner's screen.** Never
  kill or pkill; never touch a `solid` process you did not start.
- Nothing under `docs/notes/` is edited by you. Times from `date`. Honest reporting.

## What to hand back

By your final message, at most 250 words, leading with **"Can this be merged: Yes"**,
**"No"**, or **"Nothing to merge"**: which of the two it is, with the order of events of a
failing run in four lines; the counts with the repair out and in, per test; what was
changed, by commit; the other helpers of the same kind, listed; the runs (the app's whole
crate once, at the end); what you did not run.
